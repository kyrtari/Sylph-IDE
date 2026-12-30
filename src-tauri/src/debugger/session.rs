use super::{breakpoint_number, mi, Command};
use crate::{
    job,
    workspace::{err, Result},
};
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::Child,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const POLL: Duration = Duration::from_millis(20);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(12);
const DETACH_TIMEOUT: Duration = Duration::from_millis(1500);
const MAX_LINE: u64 = 1024 * 1024;

pub(super) struct Process {
    pub child: Child,
    pub job: job::Job,
}

impl Drop for Process {
    fn drop(&mut self) {
        self.job.terminate();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Pipes {
    input: SyncSender<String>,
    records: Receiver<mi::Record>,
    reader: JoinHandle<()>,
    writer: JoinHandle<()>,
}

impl Pipes {
    fn start(child: &mut Child) -> Result<Self> {
        let mut stdin = child.stdin.take().ok_or("无法打开 GDB 输入")?;
        let stdout = child.stdout.take().ok_or("无法打开 GDB 输出")?;
        let (input, commands) = mpsc::sync_channel::<String>(2);
        let (output, records) = mpsc::sync_channel(32);
        let writer = thread::Builder::new()
            .name("sylph-gdb-input".into())
            .spawn(move || {
                for request in commands {
                    if stdin.write_all(request.as_bytes()).is_err() || stdin.flush().is_err() {
                        break;
                    }
                }
            })
            .map_err(err)?;
        let reader = thread::Builder::new()
            .name("sylph-gdb-output".into())
            .spawn(move || {
                let mut reader = BufReader::new(stdout);
                let mut line = Vec::new();
                loop {
                    line.clear();
                    match (&mut reader)
                        .take(MAX_LINE + 1)
                        .read_until(b'\n', &mut line)
                    {
                        Ok(n) if n > 0 && n as u64 <= MAX_LINE => {}
                        _ => break,
                    }
                    if let Some(record) = mi::parse(&line) {
                        if output.send(record).is_err() {
                            break;
                        }
                    }
                }
            })
            .map_err(err)?;
        Ok(Self {
            input,
            records,
            reader,
            writer,
        })
    }

    fn join(self) {
        drop(self.input);
        drop(self.records);
        let _ = self.reader.join();
        let _ = self.writer.join();
    }
}

#[derive(PartialEq)]
enum Target {
    Unknown,
    Running,
    Stopped(String),
    Exited,
}

struct Mi<'a, Emit> {
    pipes: &'a Pipes,
    emit: &'a Emit,
    cancel: &'a AtomicBool,
    token: u32,
    attached: bool,
    target: Target,
    revision: u64,
    displayed: u64,
    refreshed: u64,
    pause_deadline: Option<Instant>,
    register_names: Option<Vec<String>>,
}

impl<Emit: Fn(Value) -> bool> Mi<'_, Emit> {
    fn send_event(&self, event: Value) -> Result<()> {
        (self.emit)(event)
            .then_some(())
            .ok_or_else(|| "调试面板已关闭".into())
    }

    fn publish_target(&mut self) -> Result<()> {
        if self.attached && self.displayed != self.revision {
            self.displayed = self.revision;
            match &self.target {
                Target::Running => self.send_event(json!({"kind": "running"}))?,
                Target::Stopped(reason) => {
                    self.send_event(json!({"kind": "stopped", "reason": reason}))?
                }
                Target::Unknown => {}
                Target::Exited => return Err("GDB 目标已退出".into()),
            }
        }
        Ok(())
    }

    fn set_target(&mut self, target: Target) {
        // A stopped notification can select a different thread or frame even when
        // its reason matches the previous notification.
        if target != self.target || matches!(target, Target::Stopped(_)) {
            self.revision += 1;
            self.target = target;
            self.pause_deadline = None;
        }
    }

    fn observe(&mut self, record: &mi::Record, closing: bool) -> Result<()> {
        match (record.kind, record.class.as_str()) {
            (b'&', "connection-lost") => {
                self.set_target(Target::Exited);
                return Err("与 GDB Server 的连接已中断，请检查服务后重新连接".into());
            }
            (b'*', "running") => self.set_target(Target::Running),
            (b'*', "stopped") => {
                let reason = record.data.field("reason").unwrap_or("stopped");
                self.set_target(if reason.starts_with("exited") {
                    Target::Exited
                } else {
                    Target::Stopped(reason.into())
                });
            }
            (b'=', "thread-group-exited") if self.attached => self.set_target(Target::Exited),
            _ => {}
        }
        if !closing {
            self.publish_target()?;
        }
        Ok(())
    }

    fn read(&mut self, timeout: Duration, closing: bool) -> Result<Option<mi::Record>> {
        if !closing && self.cancel.load(Ordering::Acquire) {
            return Err("已断开调试连接".into());
        }
        match self.pipes.records.recv_timeout(timeout) {
            Ok(record) => {
                self.observe(&record, closing)?;
                Ok(Some(record))
            }
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err("GDB 已退出或输出已中断".into()),
        }
    }

    fn request(&mut self, command: &str, deadline: Instant, closing: bool) -> Result<mi::Record> {
        if !closing && self.cancel.load(Ordering::Acquire) {
            return Err("已断开调试连接".into());
        }
        self.token = self.token.wrapping_add(1);
        let token = self.token;
        self.pipes
            .input
            .try_send(format!("{token}{command}\n"))
            .map_err(|_| "GDB 输入已中断或阻塞")?;
        while Instant::now() < deadline {
            let wait = deadline.saturating_duration_since(Instant::now()).min(POLL);
            if let Some(record) = self.read(wait, closing)? {
                if record.kind == b'^' && record.token == Some(token) {
                    return Ok(record);
                }
            }
        }
        let operation = command.split_ascii_whitespace().next().unwrap_or("MI");
        Err(format!("GDB 命令超时：{operation}"))
    }

    fn execute(&mut self, command: &str) -> Result<mi::Record> {
        self.request(command, Instant::now() + COMMAND_TIMEOUT, false)
    }

    fn connect(&mut self, port: u16, elf: &str) -> Result<()> {
        completed(&self.execute("-gdb-set mi-async on")?, &["done"])?;
        completed(
            &self.execute(&format!("-file-exec-and-symbols {}", mi::quote(elf)))?,
            &["done"],
        )?;
        let command = format!("-target-select remote 127.0.0.1:{port}");
        let reply = self.request(&command, Instant::now() + CONNECT_TIMEOUT, false)?;
        completed(&reply, &["connected", "done"]).map_err(|e| {
            // Some Windows builds append a system-codepage Winsock message to
            // an otherwise UTF-8 diagnostic. Keep its error number readable.
            let detail = e
                .split('\u{fffd}')
                .next()
                .unwrap_or("")
                .trim_end_matches([' ', ':']);
            let message = format!("无法连接本机 GDB Server（端口 {port}），请检查服务是否启动");
            if detail.is_empty() {
                message
            } else {
                format!("{message} · {detail}")
            }
        })?;
        self.attached = true;
        if self.target == Target::Unknown {
            let response = self.execute("-thread-info")?;
            if self.target == Target::Unknown && response.class == "done" {
                let threads = response.data.items("threads");
                if threads
                    .iter()
                    .any(|thread| thread.field("state") == Some("running"))
                {
                    self.set_target(Target::Running);
                } else if threads
                    .iter()
                    .any(|thread| thread.field("state") == Some("stopped"))
                {
                    self.set_target(Target::Stopped("connected".into()));
                }
            }
        }
        let deadline = Instant::now() + COMMAND_TIMEOUT;
        while self.target == Target::Unknown && Instant::now() < deadline {
            self.read(POLL, false)?;
        }
        if self.target == Target::Unknown {
            return Err("GDB 已连接，但未收到目标运行状态".into());
        }
        self.publish_target()
    }

    fn notify_error(&self, message: &str) -> Result<()> {
        self.send_event(json!({"kind": "error", "message": message}))
    }

    fn control(&mut self, action: Command) -> Result<()> {
        if matches!(action, Command::Pause) {
            if self.target != Target::Running {
                return self.notify_error("目标已暂停");
            }
            let reply = self.execute("-exec-interrupt")?;
            return match completed(&reply, &["done"]) {
                Ok(()) => {
                    if self.target == Target::Running {
                        self.pause_deadline = Some(Instant::now() + COMMAND_TIMEOUT);
                    }
                    Ok(())
                }
                Err(message) => self.notify_error(&message),
            };
        }
        if !matches!(self.target, Target::Stopped(_)) {
            return self.notify_error("请先暂停目标");
        }
        match action {
            Command::Resume(command) => {
                let revision = self.revision;
                let reply = self.execute(command)?;
                if let Err(message) = completed(&reply, &["running", "done"]) {
                    return self.notify_error(&message);
                }
                if reply.class == "running" && self.revision == revision {
                    self.set_target(Target::Running);
                    self.publish_target()?;
                }
            }
            Command::Add {
                path,
                location,
                line,
            } => {
                let command = format!(
                    "-break-insert --source {} --line {line}",
                    mi::quote(&location)
                );
                let reply = self.execute(&command)?;
                if let Err(message) = completed(&reply, &["done"]) {
                    return self.notify_error(&message);
                }
                let number = reply
                    .data
                    .get("bkpt")
                    .and_then(|breakpoint| breakpoint.field("number"));
                if let Some(number) = number.filter(|number| breakpoint_number(number)) {
                    self.send_event(
                        json!({"kind": "added", "number": number, "path": path, "line": line}),
                    )?;
                } else {
                    self.notify_error("GDB 未返回有效的断点编号")?;
                }
            }
            Command::Remove { number } => {
                let reply = self.execute(&format!("-break-delete {number}"))?;
                match completed(&reply, &["done"]) {
                    Ok(()) => self.send_event(json!({"kind": "removed", "number": number}))?,
                    Err(message) => self.notify_error(&message)?,
                }
            }
            Command::Pause => unreachable!(),
        }
        Ok(())
    }

    fn refresh(&mut self) -> Result<()> {
        let revision = self.revision;
        self.refreshed = revision;
        let stack = self.execute("-stack-list-frames 0 63")?;
        if self.revision != revision {
            return Ok(());
        }
        match completed(&stack, &["done"]) {
            Ok(()) => self.send_event(json!({"kind": "stack", "frames": frames(&stack.data)}))?,
            Err(message) => self.notify_error(&message)?,
        }
        if self.register_names.is_none() {
            let reply = self.execute("-data-list-register-names")?;
            match completed(&reply, &["done"]) {
                Ok(()) => {
                    self.register_names = Some(
                        reply
                            .data
                            .items("register-names")
                            .iter()
                            .map(|name| name.text().unwrap_or_default().to_owned())
                            .collect(),
                    );
                }
                Err(message) => return self.notify_error(&message),
            }
        }
        if self.revision == revision {
            let reply = self.execute("-data-list-register-values x")?;
            if self.revision == revision {
                match completed(&reply, &["done"]) {
                    Ok(()) => {
                        let names = self.register_names.as_deref().unwrap_or_default();
                        self.send_event(json!({"kind": "registers", "registers": registers(&reply.data, names)}))?;
                    }
                    Err(message) => self.notify_error(&message)?,
                }
            }
        }
        Ok(())
    }

    fn run(&mut self, port: u16, elf: &str, actions: Receiver<Command>) -> Result<()> {
        self.connect(port, elf)?;
        loop {
            if self.cancel.load(Ordering::Acquire) {
                return Ok(());
            }
            if self
                .pause_deadline
                .is_some_and(|deadline| Instant::now() >= deadline)
            {
                return Err("等待目标暂停超时".into());
            }
            // Drain pending state notifications before deciding whether a control is valid.
            if self.read(Duration::ZERO, false)?.is_some() {
                continue;
            }
            match actions.try_recv() {
                Ok(action) => self.control(action)?,
                Err(TryRecvError::Disconnected) => return Ok(()),
                Err(TryRecvError::Empty)
                    if self.refreshed != self.revision
                        && matches!(self.target, Target::Stopped(_)) =>
                {
                    self.refresh()?;
                }
                Err(TryRecvError::Empty) => {
                    self.read(POLL, false)?;
                }
            }
        }
    }

    fn disconnect(&mut self) -> Result<()> {
        if self.target == Target::Exited || (!self.attached && self.target == Target::Unknown) {
            return Ok(());
        }
        let deadline = Instant::now() + DETACH_TIMEOUT;
        if self.target == Target::Running {
            let _ = self.request("-exec-interrupt", deadline, true);
            while self.target == Target::Running && Instant::now() < deadline {
                self.read(POLL, true)?;
            }
        }
        if self.target == Target::Exited {
            return Ok(());
        }
        let reply = self.request("-target-detach", deadline, true)?;
        completed(&reply, &["done"])?;
        let _ = self.request("-gdb-exit", deadline, true);
        Ok(())
    }
}

fn completed(record: &mi::Record, accepted: &[&str]) -> Result<()> {
    if accepted.contains(&record.class.as_str()) {
        Ok(())
    } else {
        Err(record.data.field("msg").unwrap_or(&record.class).into())
    }
}

fn frames(data: &mi::Value) -> Vec<Value> {
    data.items("stack")
        .iter()
        .filter_map(|item| {
            let frame = item.get("frame").unwrap_or(item);
            let level = frame.field("level")?.parse::<u32>().ok()?;
            let path = frame
                .field("fullname")
                .or_else(|| frame.field("file"))
                .filter(|path| Path::new(path).is_absolute() && !path.chars().any(char::is_control))
                .unwrap_or_default();
            let line = frame
                .field("line")
                .and_then(|line| line.parse::<u32>().ok())
                .unwrap_or_default();
            Some(json!({
                "level": level,
                "func": frame.field("func").unwrap_or("??"),
                "path": path,
                "line": line,
                "address": frame.field("addr").unwrap_or_default(),
            }))
        })
        .collect()
}

fn registers(data: &mi::Value, names: &[String]) -> Vec<Value> {
    data.items("register-values")
        .iter()
        .filter_map(|register| {
            let number = register.field("number")?.parse::<usize>().ok()?;
            let name = names.get(number)?.as_str();
            let value = register.field("value")?;
            (!name.is_empty()).then(|| json!({"name": name, "value": value}))
        })
        .collect()
}

struct Finished<'a>(&'a AtomicBool);

impl Drop for Finished<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

pub(super) fn run(
    mut process: Process,
    port: u16,
    elf: String,
    actions: Receiver<Command>,
    cancel: &AtomicBool,
    finished: &AtomicBool,
    emit: impl Fn(Value) -> bool,
) -> String {
    let _finished = Finished(finished);
    let message = match Pipes::start(&mut process.child) {
        Ok(pipes) => {
            let mut mi = Mi {
                pipes: &pipes,
                emit: &emit,
                cancel,
                token: 0,
                attached: false,
                target: Target::Unknown,
                revision: 0,
                displayed: 0,
                refreshed: 0,
                pause_deadline: None,
                register_names: None,
            };
            let mut message = mi
                .run(port, &elf, actions)
                .err()
                .unwrap_or_else(|| "已断开调试连接".into());
            if let Err(err) = mi.disconnect() {
                if cancel.load(Ordering::Acquire) {
                    message = format!("已结束 GDB 进程，未能确认分离：{err}");
                }
            }
            drop(process);
            pipes.join();
            message
        }
        Err(message) => {
            drop(process);
            message
        }
    };
    finished.store(true, Ordering::Release);
    emit(json!({"kind": "closed", "message": message}));
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_frames_without_claiming_relative_source_paths() {
        let data = mi::parse(br#"1^done,stack=[frame={level="0",addr="0x1234",func="main",file="main.c",line="15"},frame={level="1",addr="0x0"}]"#).unwrap().data;
        assert_eq!(
            frames(&data),
            vec![
                json!({"level":0,"func":"main","path":"","line":15,"address":"0x1234"}),
                json!({"level":1,"func":"??","path":"","line":0,"address":"0x0"}),
            ]
        );
    }

    #[test]
    fn register_values_match_numeric_indices_including_unnamed_slots() {
        let data = mi::parse(br#"2^done,register-values=[{number="0",value="0xa"},{number="2",value="0xb"},{number="1",value="0x0"}]"#).unwrap().data;
        assert_eq!(
            registers(&data, &["r0".into(), "".into(), "pc".into()]),
            vec![
                json!({"name":"r0","value":"0xa"}),
                json!({"name":"pc","value":"0xb"}),
            ]
        );
    }
}
