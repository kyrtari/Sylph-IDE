//! Resolve the user's choice once per task, including both halves of Build & Flash.
use crate::workspace::{canonical, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn default_dir() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("sylph-ide").join("logs");
    }
    if let Some(home) = std::env::var_os("USERPROFILE") {
        return PathBuf::from(home).join(".sylph-ide").join("logs");
    }
    std::env::temp_dir().join("sylph-ide-logs")
}

fn directory(path: &Path, create: bool) -> Result<PathBuf> {
    if !path.is_absolute() {
        return Err("请填写日志目录的绝对路径".into());
    }
    if create {
        fs::create_dir_all(path)
            .map_err(|e| format!("无法创建日志目录 {} · {e}", path.display()))?;
    }
    if !path.is_dir() {
        return Err(format!(
            "日志目录不可用，请在工作台设置中重新选择 · {}",
            path.display()
        ));
    }
    canonical(path)
}

pub fn validate(input: &str) -> Result<String> {
    let dir = directory(Path::new(input.trim()), true)?;
    let probe = tempfile::Builder::new()
        .prefix(".sylph-write-")
        .tempfile_in(&dir)
        .map_err(|e| format!("日志目录不可写 · {e}"))?;
    probe
        .close()
        .map_err(|e| format!("无法清理日志目录的写入测试文件 · {e}"))?;
    Ok(dir.display().to_string())
}

#[derive(Clone)]
pub struct TaskLogs {
    pub build: PathBuf,
    pub flash: PathBuf,
}

impl TaskLogs {
    pub fn new(input: Option<&str>, id: &str, timestamp: u128) -> Result<Self> {
        let dir = match input {
            Some(path) => directory(Path::new(path), false)?,
            None => directory(&default_dir(), true)?,
        };
        Ok(Self {
            build: dir.join(format!("{id}-{timestamp}.log")),
            flash: dir.join(format!("{id}-flash-{timestamp}.log")),
        })
    }

    pub fn check_output(&self, output: &Path) -> Result<()> {
        // A clean/pristine operation can remove anything inside this directory.
        if self
            .build
            .ancestors()
            .skip(1)
            .any(|p| p.as_os_str().eq_ignore_ascii_case(output.as_os_str()))
        {
            return Err("日志目录位于构建输出内，请在工作台设置中选择独立目录".into());
        }
        Ok(())
    }

    pub fn is_log_event(&self, path: &Path, kind: notify::EventKind) -> bool {
        use notify::{event::ModifyKind, EventKind};
        // Windows also reports FILE_ACTION_MODIFIED on the parent directory
        // when a new log is created. Never exclude its other children or renames.
        path == self.build
            || path == self.flash
            || (Some(path) == self.build.parent()
                && matches!(
                    kind,
                    EventKind::Modify(ModifyKind::Any | ModifyKind::Metadata(_))
                ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_directory_is_writable_and_scoped_to_the_task() {
        let temp = tempfile::tempdir().unwrap();
        let raw = temp.path().join("本机 日志");
        let saved = validate(raw.to_str().unwrap()).unwrap();
        assert_eq!(fs::read_dir(&saved).unwrap().count(), 0);
        let logs = TaskLogs::new(Some(&saved), "task-42", 100).unwrap();
        assert_eq!(logs.build, Path::new(&saved).join("task-42-100.log"));
        assert_eq!(logs.flash, Path::new(&saved).join("task-42-flash-100.log"));
        assert!(logs.check_output(Path::new(&saved)).is_err());
        assert!(logs.check_output(&raw.with_file_name("build")).is_ok());
    }

    #[test]
    fn log_events_do_not_mask_source_edits() {
        use notify::{
            event::{ModifyKind, RemoveKind},
            EventKind,
        };
        let temp = tempfile::tempdir().unwrap();
        let logs = TaskLogs::new(temp.path().to_str(), "task-7", 10).unwrap();
        let dir = logs.build.parent().unwrap();
        let modified = EventKind::Modify(ModifyKind::Any);
        assert!(logs.is_log_event(&logs.build, modified));
        assert!(logs.is_log_event(&logs.flash, modified));
        assert!(logs.is_log_event(dir, modified));
        assert!(!logs.is_log_event(&dir.join("main.c"), modified));
        assert!(!logs.is_log_event(dir, EventKind::Remove(RemoveKind::Folder)));
    }

    #[test]
    fn invalid_or_disappeared_directory_never_falls_back() {
        assert!(validate("relative/logs").is_err());
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("file");
        fs::write(&file, "keep").unwrap();
        assert!(validate(file.to_str().unwrap()).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "keep");
        let missing = temp.path().join("missing");
        assert!(TaskLogs::new(missing.to_str(), "task-1", 1).is_err());
        assert!(!missing.exists());
    }
}
