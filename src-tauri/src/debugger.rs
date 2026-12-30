mod mi;
mod session;

use crate::{
    build, environment,
    insights::Context,
    job,
    workspace::{canonical, err, is_link, Result, Scope, Workspace},
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender, TrySendError},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Continue,
    Pause,
    Next,
    Step,
    Finish,
    Add { path: String, line: u32 },
    Remove { number: String },
}

enum Command {
    Resume(&'static str),
    Pause,
    Add {
        path: String,
        location: String,
        line: u32,
    },
    Remove {
        number: String,
    },
}

struct Session {
    id: String,
    project: Scope,
    roots: Vec<PathBuf>,
    actions: SyncSender<Command>,
    cancel: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    worker: Option<JoinHandle<String>>,
}

impl Session {
    fn close(&mut self) -> String {
        self.cancel.store(true, Ordering::Release);
        self.worker
            .take()
            .and_then(|worker| worker.join().ok())
            .unwrap_or_else(|| "GDB 会话异常结束".into())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if self.worker.is_some() {
            self.close();
        }
    }
}

#[derive(Default)]
pub struct Service(Mutex<Option<Session>>);

impl Service {
    pub fn start(
        &self,
        ws: &Workspace,
        id: String,
        context: Context,
        port: u16,
        emit: impl Fn(Value) -> bool + Send + 'static,
    ) -> Result<()> {
        if port == 0 {
            return Err("GDB server 端口须介于 1 和 65535".into());
        }
        if id.trim().is_empty() {
            return Err("缺少调试会话标识".into());
        }
        let mut slot = self.0.lock().map_err(err)?;
        if slot
            .as_ref()
            .is_some_and(|s| !s.finished.load(Ordering::Acquire))
        {
            return Err("请先断开当前调试连接".into());
        }
        drop(slot.take());

        let project = context.project.clone();
        let (build, snapshot) = context.resolve(ws)?;
        let elf = elf_path(&build.build_dir)?;
        let gdb = environment::exe(&snapshot, "gdb").map_err(|message| {
            snapshot
                .checks
                .get("gdb")
                .map_or(message, |check| check.message.clone())
        })?;
        let args = [
            "--interpreter=mi2",
            "-nx",
            "-q",
            "-iex",
            "set auto-load off",
            "-iex",
            "set tcp auto-retry off",
        ];
        let mut cmd = environment::build_command(&snapshot, gdb, &args, &build.project_root);
        cmd.env_remove("DEBUGINFOD_URLS")
            .env("LC_MESSAGES", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut roots = vec![build.project_root];
        if let Some(source) = snapshot.paths.get("source") {
            roots.push(canonical(Path::new(source))?);
        }
        let (child, job) = job::spawn(&mut cmd).map_err(|e| format!("无法启动 GDB：{e}"))?;
        let process = session::Process { child, job };
        let cancel = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let (actions, rx) = mpsc::sync_channel(8);
        let worker = thread::Builder::new()
            .name("sylph-gdb".into())
            .spawn({
                let cancel = Arc::clone(&cancel);
                let finished = Arc::clone(&finished);
                move || session::run(process, port, elf, rx, &cancel, &finished, emit)
            })
            .map_err(err)?;
        *slot = Some(Session {
            id,
            project,
            roots,
            actions,
            cancel,
            finished,
            worker: Some(worker),
        });
        Ok(())
    }

    pub fn action(&self, ws: &Workspace, id: &str, action: Action) -> Result<()> {
        let slot = self.0.lock().map_err(err)?;
        let session = slot
            .as_ref()
            .filter(|s| {
                s.id == id && !s.finished.load(Ordering::Acquire) && ws.is_trusted(&s.project)
            })
            .ok_or("调试会话已关闭，或当前工程已切换")?;
        let request = match action {
            Action::Continue => Command::Resume("-exec-continue"),
            Action::Pause => Command::Pause,
            Action::Next => Command::Resume("-exec-next"),
            Action::Step => Command::Resume("-exec-step"),
            Action::Finish => Command::Resume("-exec-finish"),
            Action::Add { path, line } => {
                if line == 0 || line > i32::MAX as u32 {
                    return Err("断点行号无效".into());
                }
                let location = breakpoint_path(&path, &session.roots)?;
                Command::Add {
                    path,
                    location,
                    line,
                }
            }
            Action::Remove { number } => {
                if !breakpoint_number(&number) {
                    return Err("断点编号无效".into());
                }
                Command::Remove { number }
            }
        };
        session
            .actions
            .try_send(request)
            .map_err(|error| match error {
                TrySendError::Full(_) => "调试命令队列已满，请稍候".into(),
                TrySendError::Disconnected(_) => "调试会话已关闭".into(),
            })
    }

    pub fn stop(&self, id: Option<&str>) -> String {
        let Ok(mut slot) = self.0.lock() else {
            return "调试会话不可用".into();
        };
        if let Some(mut session) = slot.take_if(|s| id.is_none_or(|id| s.id == id)) {
            return session.close();
        }
        "已断开调试连接".into()
    }

    pub fn active(&self) -> bool {
        self.0.lock().is_ok_and(|slot| {
            slot.as_ref()
                .is_some_and(|s| !s.finished.load(Ordering::Acquire))
        })
    }
}

fn elf_path(directory: &Path) -> Result<String> {
    let output = directory.join("zephyr");
    let file = output.join("zephyr.elf");
    let within = fs::symlink_metadata(&output).is_ok_and(|meta| meta.is_dir() && !is_link(&meta))
        && build::regular(&file);
    if !within {
        return Err("当前构建缺少普通文件 zephyr/zephyr.elf".into());
    }
    let actual = canonical(&file)?;
    if !actual.starts_with(canonical(directory)?) {
        return Err("zephyr.elf 路径超出当前构建目录".into());
    }
    gdb_path(&actual)
}

fn gdb_path(path: &Path) -> Result<String> {
    let path = path.to_str().ok_or("不支持此路径编码")?;
    #[cfg(windows)]
    let path = path.replace('\\', "/");
    #[cfg(not(windows))]
    let path = path.to_owned();
    Ok(path)
}

fn breakpoint_path(raw: &str, roots: &[PathBuf]) -> Result<String> {
    let path = Path::new(raw);
    if !path.is_absolute() || raw.chars().any(char::is_control) || !build::regular(path) {
        return Err("请选择工程或 Zephyr 源码中的绝对文件路径".into());
    }
    let path = canonical(path)?;
    if !roots.iter().any(|root| path.starts_with(root)) {
        return Err("断点文件超出当前工程和 Zephyr 源码目录".into());
    }
    gdb_path(&path)
}

fn breakpoint_number(number: &str) -> bool {
    number.bytes().all(|b| b.is_ascii_digit()) && number.parse::<u32>().is_ok_and(|n| n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_uses_canonical_regular_file_in_allowed_roots() {
        let root = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let file = root.path().join("with space.c");
        let outside = other.path().join("outside.c");
        fs::write(&file, "").unwrap();
        fs::write(&outside, "").unwrap();
        let roots = [canonical(root.path()).unwrap()];
        assert!(breakpoint_path(file.to_str().unwrap(), &roots).is_ok());
        assert!(breakpoint_path(outside.to_str().unwrap(), &roots).is_err());
        assert!(breakpoint_path("relative.c", &roots).is_err());
        assert!(breakpoint_path(root.path().to_str().unwrap(), &roots).is_err());
        assert!(breakpoint_path("with\nnewline.c", &roots).is_err());
    }

    #[test]
    fn elf_must_be_a_regular_build_artifact() {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("zephyr");
        fs::create_dir(&output).unwrap();
        assert!(elf_path(root.path()).is_err());
        fs::write(output.join("zephyr.elf"), b"ELF").unwrap();
        assert!(elf_path(root.path())
            .unwrap()
            .ends_with("/zephyr/zephyr.elf"));
    }

    #[test]
    fn breakpoint_numbers_cannot_add_commands() {
        assert!(breakpoint_number("42"));
        for invalid in ["", "0", "+1", "1.2", "1\n-exec-continue", "1 2"] {
            assert!(!breakpoint_number(invalid));
        }
    }
}
