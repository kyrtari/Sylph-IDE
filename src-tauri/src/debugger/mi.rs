// GDB/MI output is a tuple of named fields with nested tuples and lists. Older
// commands such as -stack-list-frames also return lists of named results.
#[derive(Debug, PartialEq)]
pub(super) enum Value {
    Text(String),
    Tuple(Vec<(String, Value)>),
    List(Vec<Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Self::Tuple(fields) => fields.iter().find(|(name, _)| name == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn field(&self, key: &str) -> Option<&str> {
        self.get(key)?.text()
    }

    pub fn items(&self, key: &str) -> &[Value] {
        match self.get(key) {
            Some(Self::List(values)) => values,
            _ => &[],
        }
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct Record {
    pub token: Option<u32>,
    pub kind: u8,
    pub class: String,
    pub data: Value,
}

struct Parser<'a>(&'a [u8]);

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.0.first().copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.0 = &self.0[1..];
            true
        } else {
            false
        }
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.0 = &self.0[1..];
        Some(byte)
    }

    fn span(&mut self, matches: impl Fn(u8) -> bool) -> &'a [u8] {
        let len = self.0.iter().take_while(|&&byte| matches(byte)).count();
        let (taken, rest) = self.0.split_at(len);
        self.0 = rest;
        taken
    }

    fn name(&mut self) -> Option<String> {
        let bytes = self.span(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
        (!bytes.is_empty()).then(|| String::from_utf8_lossy(bytes).into_owned())
    }

    fn string(&mut self) -> Option<String> {
        if !self.take(b'"') {
            return None;
        }
        let mut bytes = Vec::new();
        loop {
            let byte = match self.next()? {
                b'"' => return Some(String::from_utf8_lossy(&bytes).into_owned()),
                b'\\' => match self.next()? {
                    b'a' => 7,
                    b'b' => 8,
                    b't' => b'\t',
                    b'n' => b'\n',
                    b'v' => 11,
                    b'f' => 12,
                    b'r' => b'\r',
                    b @ b'0'..=b'7' => {
                        let mut value = b - b'0';
                        for _ in 0..2 {
                            let Some(digit @ b'0'..=b'7') = self.peek() else {
                                break;
                            };
                            self.next();
                            value = value.wrapping_mul(8).wrapping_add(digit - b'0');
                        }
                        value
                    }
                    b => b,
                },
                b => b,
            };
            bytes.push(byte);
        }
    }

    fn result(&mut self, depth: usize) -> Option<(String, Value)> {
        let name = self.name()?;
        self.take(b'=').then_some(())?;
        Some((name, self.value(depth)?))
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth >= 32 {
            return None;
        }
        match self.peek()? {
            b'"' => self.string().map(Value::Text),
            b'{' => {
                self.next();
                self.sequence(b'}', |parser| parser.result(depth + 1))
                    .map(Value::Tuple)
            }
            b'[' => {
                self.next();
                self.sequence(b']', |parser| match parser.peek()? {
                    b'"' | b'{' | b'[' => parser.value(depth + 1),
                    _ => Some(Value::Tuple(vec![parser.result(depth + 1)?])),
                })
                .map(Value::List)
            }
            _ => None,
        }
    }

    fn sequence<T>(
        &mut self,
        end: u8,
        mut element: impl FnMut(&mut Self) -> Option<T>,
    ) -> Option<Vec<T>> {
        let mut items = Vec::new();
        if !self.take(end) {
            loop {
                items.push(element(self)?);
                if self.take(end) {
                    break;
                }
                if !self.take(b',') {
                    return None;
                }
            }
        }
        Some(items)
    }
}

pub(super) fn parse(line: &[u8]) -> Option<Record> {
    let mut parser = Parser(line.trim_ascii_end());
    let digits = parser.span(|b| b.is_ascii_digit());
    let token = if digits.is_empty() {
        None
    } else {
        Some(std::str::from_utf8(digits).ok()?.parse().ok()?)
    };
    let kind = parser.next()?;
    // Windows GDB can remain alive without a thread-group-exited notification
    // after its remote socket vanishes. Only inspect GDB's own diagnostic stream.
    if kind == b'&' {
        let text = parser.string()?;
        return (text.starts_with("warning: Exception condition detected on fd ")
            || text.starts_with("Remote connection closed")
            || text.starts_with("Remote communication error"))
        .then(|| Record {
            token,
            kind,
            class: "connection-lost".into(),
            data: Value::Text(text),
        });
    }
    if !matches!(kind, b'^' | b'*' | b'=') {
        return None;
    }
    let class = parser.name()?;
    let mut fields = Vec::new();
    while parser.take(b',') {
        fields.push(parser.result(0)?);
    }
    parser.0.is_empty().then_some(Record {
        token,
        kind,
        class,
        data: Value::Tuple(fields),
    })
}

pub(super) fn quote(text: &str) -> String {
    use std::fmt::Write;
    let mut result = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' | '\\' => {
                result.push('\\');
                result.push(ch);
            }
            ch if ch.is_ascii_control() => {
                let _ = write!(result, "\\{:03o}", u32::from(ch));
            }
            ch => result.push(ch),
        }
    }
    result.push('"');
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_token_and_named_stack_frames() {
        let response = parse(br#"42^done,stack=[frame={level="0",func="main",fullname="D:\\src\\main.c",line="10"},frame={level="1",addr="0x0"}]"#).unwrap();
        assert_eq!(response.token, Some(42));
        assert_eq!(response.class, "done");
        let frames = response.data.items("stack");
        assert_eq!(frames.len(), 2);
        assert_eq!(
            frames[0].get("frame").unwrap().field("fullname"),
            Some(r"D:\src\main.c")
        );
    }

    #[test]
    fn parses_values_and_async_stop_reasons() {
        let record = parse(br#"*stopped,reason="breakpoint-hit",frame={args=[{name="argc",value="1"}]},stopped-threads=["all"]"#).unwrap();
        assert_eq!(record.token, None);
        assert_eq!(record.kind, b'*');
        assert_eq!(record.data.field("reason"), Some("breakpoint-hit"));
        assert_eq!(record.data.items("stopped-threads")[0].text(), Some("all"));
    }

    #[test]
    fn decodes_octal_utf8_and_quotes_c_strings() {
        let record = parse(br#"1^error,msg="\344\275\240\345\245\275\n\"""#).unwrap();
        assert_eq!(record.data.field("msg"), Some("你好\n\""));
        let path = "D:\\工程目录\\file with space.c\n\"";
        assert_eq!(
            Parser(quote(path).as_bytes()).string().as_deref(),
            Some(path)
        );
        assert!(!quote(path).contains('\n'));
    }

    #[test]
    fn detects_windows_socket_loss_but_ignores_target_output() {
        let warning = br#"&"warning: Exception condition detected on fd 404\n""#;
        assert_eq!(parse(warning).unwrap().class, "connection-lost");
        assert!(parse(br#"@"Remote connection closed\n""#).is_none());
        assert!(parse(br#"&"warning: unrelated\n""#).is_none());
    }

    #[test]
    fn ignores_streams_and_rejects_incomplete_or_deep_records() {
        assert!(parse(b"(gdb) ").is_none());
        assert!(parse(br#"~"hello\n""#).is_none());
        assert!(parse(b"1^done,stack=[").is_none());
        let deep = format!("^done,data={}{:?}{}", "[".repeat(40), "a", "]".repeat(40));
        assert!(parse(deep.as_bytes()).is_none());
    }
}
