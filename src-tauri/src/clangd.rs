use crate::{
    build, environment,
    insights::Context,
    job,
    workspace::{err, Result, Scope, Workspace},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::Stdio,
    sync::{
        mpsc::{sync_channel, SyncSender},
        Mutex,
    },
    thread,
};

const MAX_FRAME: usize = 16 * 1024 * 1024;

// The GCC command line stays untouched on disk. Preserve quoting and paths with spaces.
fn unsupported(flag: &str) -> bool {
    matches!(
        flag,
        "-fno-printf-return-value" | "-mfp16-format=ieee" | "-fno-reorder-functions"
    )
}
fn filter_command(command: &str) -> String {
    let mut quote = None;
    let mut escape = false;
    let mut start = 0;
    let mut output = String::new();
    for (i, c) in command.char_indices().chain([(command.len(), ' ')]) {
        if escape {
            escape = false;
            continue;
        }
        if c == '\\' {
            escape = true;
            continue;
        }
        if matches!(c, '"' | '\'') {
            if quote == Some(c) {
                quote = None
            } else if quote.is_none() {
                quote = Some(c)
            }
        }
        if quote.is_none() && c.is_whitespace() {
            let word = &command[start..i];
            if !unsupported(word.trim_matches('"')) {
                output.push_str(word);
                if i < command.len() {
                    output.push(c)
                }
            }
            start = i + c.len_utf8();
        }
    }
    if start <= command.len() {
        output.push_str(&command[start..]);
    }
    output
}

fn database(dir: &Path, base: &Path, mut digest: Sha256) -> Result<std::path::PathBuf> {
    let path = dir.join("compile_commands.json");
    if !build::regular(&path) || fs::metadata(&path).map_err(err)?.len() > 64 * 1024 * 1024 {
        return Err(
            "缺少有效的 compile_commands.json，请开启 CMAKE_EXPORT_COMPILE_COMMANDS 后重新构建"
                .into(),
        );
    }
    let mut entries: Vec<Value> =
        serde_json::from_reader(BufReader::new(fs::File::open(path).map_err(err)?)).map_err(err)?;
    if entries.is_empty() {
        return Err("编译数据库为空".into());
    }
    let mut directories = std::collections::HashSet::new();
    for entry in &mut entries {
        if entry["file"].as_str().is_none() || entry["directory"].as_str().is_none() {
            return Err("编译数据库缺少文件或工作目录".into());
        }
        let directory = entry["directory"].as_str().unwrap_or_default();
        if directories.insert(directory.to_owned()) {
            let actual = crate::workspace::canonical(Path::new(directory))?;
            if !actual.starts_with(dir) {
                return Err("编译数据库指向其他构建目录，请重新构建当前配置".into());
            }
        }
        if let Some(args) = entry.get_mut("arguments").and_then(Value::as_array_mut) {
            args.retain(|arg| !arg.as_str().is_some_and(unsupported));
        } else if let Some(cmd) = entry["command"].as_str() {
            entry["command"] = Value::String(filter_command(cmd));
        } else {
            return Err("编译数据库缺少命令".into());
        }
    }
    let bytes = serde_json::to_vec(&entries).map_err(err)?;
    digest.update(&bytes);
    let key: String = digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let path = crate::cache::database(base, &key)?;
    let db = path.join("compile_commands.json");
    if fs::read(&db).ok().as_deref() != Some(&bytes) {
        crate::storage::atomic(&db, &bytes, false)?;
    }
    Ok(path)
}

fn read_message(reader: &mut impl BufRead) -> Result<Value> {
    let mut length = None;
    let mut line = String::new();
    for _ in 0..16 {
        line.clear();
        if reader
            .by_ref()
            .take(4096)
            .read_line(&mut line)
            .map_err(err)?
            == 0
        {
            return Err("clangd 已退出".into());
        }
        if line.trim().is_empty() {
            let mut body = vec![0; length.ok_or("缺少 Content-Length")?];
            reader.read_exact(&mut body).map_err(err)?;
            return serde_json::from_slice(&body).map_err(err);
        }
        if let Some(n) = line.strip_prefix("Content-Length:") {
            length = Some(
                n.trim()
                    .parse::<usize>()
                    .ok()
                    .filter(|n| *n <= MAX_FRAME)
                    .ok_or("clangd 消息长度无效")?,
            );
        }
    }
    Err("clangd 消息头过长".into())
}

struct Session {
    id: String,
    project: Scope,
    writer: SyncSender<Vec<u8>>,
    job: job::Job,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.job.terminate();
    }
}

#[derive(Default)]
pub struct Service(Mutex<Option<Session>>);

impl Service {
    pub fn clear(&self, base: &Path) -> Result<()> {
        let mut guard = self.0.lock().map_err(err)?;
        guard.take();
        crate::cache::clear(base)
    }

    pub fn stop(&self, id: Option<&str>) {
        if let Ok(mut guard) = self.0.lock() {
            if guard
                .as_ref()
                .is_some_and(|s| id.is_none_or(|id| s.id == id))
            {
                guard.take();
            }
        }
    }

    pub fn send(&self, ws: &Workspace, id: &str, message: Value) -> Result<()> {
        let guard = self.0.lock().map_err(err)?;
        let session = guard
            .as_ref()
            .filter(|s| s.id == id && ws.is_trusted(&s.project))
            .ok_or("语言服务已切换")?;
        let data = serde_json::to_vec(&message).map_err(err)?;
        if data.len() > MAX_FRAME {
            return Err("语言服务消息过大".into());
        }
        session.writer.try_send(data).map_err(err)
    }

    pub fn start(
        &self,
        ws: &Workspace,
        id: String,
        context: Context,
        base: &Path,
        background: bool,
        emit: impl Fn(Value) -> bool + Send + 'static,
    ) -> Result<()> {
        let project = context.project.clone();
        let mut digest = Sha256::new();
        digest.update(serde_json::to_vec(&context).map_err(err)?);
        let (build, snapshot) = context.resolve(ws)?;
        let exe = environment::exe(&snapshot, "clangd")
            .map_err(|_| "请在 Zephyr 环境中选择有效的 clangd.exe")?;
        digest.update(format!(
            "{:?}",
            fs::metadata(exe).and_then(|m| m.modified()).map_err(err)?
        ));
        let mut guard = self.0.lock().map_err(err)?;
        let cache = database(&build.build_dir, base, digest)?;
        let mut cmd = environment::build_command(
            &snapshot,
            exe,
            &[
                if background {
                    "--background-index"
                } else {
                    "--background-index=false"
                },
                "--enable-config=false",
                "--header-insertion=never",
                "--pch-storage=memory",
                "--log=error",
                "-j=2",
            ],
            &build.project_root,
        );
        cmd.arg(format!("--compile-commands-dir={}", cache.display()))
            .env("TMP", &cache)
            .env("TEMP", &cache)
            .env("TMPDIR", &cache)
            .env("LOCALAPPDATA", &cache)
            .env("XDG_CACHE_HOME", &cache)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if !ws.is_trusted(&project) {
            return Err("工程已切换或信任已撤销".into());
        }
        guard.take();
        let (mut child, job) = job::spawn(&mut cmd).map_err(err)?;
        let mut input = child.stdin.take().ok_or("无法写入 clangd")?;
        let mut output = BufReader::new(child.stdout.take().ok_or("无法读取 clangd")?);
        let (writer, queue) = sync_channel::<Vec<u8>>(32);
        thread::spawn(move || {
            for data in queue {
                if write!(input, "Content-Length: {}\r\n\r\n", data.len())
                    .and_then(|_| input.write_all(&data))
                    .and_then(|_| input.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        thread::spawn(move || {
            let reason = loop {
                match read_message(&mut output) {
                    Ok(message) => {
                        if !emit(message) {
                            break "通道已关闭".to_string();
                        }
                    }
                    Err(reason) => break reason,
                }
            };
            let _ = child.kill();
            let _ = child.wait();
            emit(json!({"closed":reason}));
        });
        *guard = Some(Session {
            id,
            project,
            writer,
            job,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cached_database_preserves_inputs_and_rejects_stale_directories() {
        let root = tempfile::tempdir().unwrap();
        let dir = dunce::canonicalize(root.path()).unwrap();
        let file = dir.join("compile_commands.json");
        assert!(database(&dir, &dir, Sha256::new()).is_err());
        let mut commands = json!([{"file":"main.c","directory":dir,"arguments":["gcc","-mfp16-format=ieee","-DTEST","main.c"]}]);
        let original = commands.to_string();
        fs::write(&file, &original).unwrap();
        let temporary = database(&dir, &dir, Sha256::new()).unwrap();
        let data: Value =
            serde_json::from_slice(&fs::read(temporary.join("compile_commands.json")).unwrap())
                .unwrap();
        assert_eq!(data[0]["arguments"], json!(["gcc", "-DTEST", "main.c"]));
        assert_eq!(fs::read_to_string(&file).unwrap(), original);
        commands[0]["directory"] = json!(dir.parent().unwrap());
        fs::write(&file, commands.to_string()).unwrap();
        assert!(database(&dir, &dir, Sha256::new()).is_err());
    }
    #[test]
    fn gcc_flags_preserve_quoted_defines() {
        assert_eq!(
            filter_command(
                r#""D:\my sdk\gcc" -fno-reorder-functions -DMSG="a -mfp16-format=ieee b" -mfp16-format=ieee main.c"#
            ),
            r#""D:\my sdk\gcc" -DMSG="a -mfp16-format=ieee b" main.c"#
        );
    }
    #[test]
    fn framing_is_byte_based_and_bounded() {
        let data = r#"{"name":"测试"}"#;
        let frame = format!("Content-Length: {}\r\n\r\n{}", data.len(), data);
        assert_eq!(read_message(&mut frame.as_bytes()).unwrap()["name"], "测试");
        assert!(read_message(&mut &b"Content-Length: 999999999\r\n\r\n"[..]).is_err());
    }
}
