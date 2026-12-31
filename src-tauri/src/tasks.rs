use crate::{
    build::{self, BuildConfig, CacheCheck, Diagnostic, ImageStats},
    environment::{self, EnvSnapshot, Snapshots},
    job::{self, Job},
    task_logs::TaskLogs,
    workspace::{err, Result, Scope, Workspace},
};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::PathBuf,
    process::Stdio,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc, Mutex, RwLock,
    },
    thread::JoinHandle,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Serialize, Clone, Debug)]
pub struct LogLine {
    pub seq: u64,
    pub stream: String,
    pub text: String,
    pub diag: Option<Diagnostic>,
}

#[derive(Serialize, Clone, Debug)]
pub struct LogBatch {
    pub lines: Vec<LogLine>,
}

#[derive(Serialize, Clone, Debug)]
pub struct BuildTask {
    pub task_id: String,
    pub action: String,
    pub config: BuildConfig,
    pub snapshot_id: String,
    pub status: String,
    pub exit_code: Option<i32>,
    pub started_at: u64,
    pub finished_at: u64,
    pub cwd: String,
    pub exe: String,
    pub args: Vec<String>,
    pub log_path: String,
    pub evidence_complete: bool,
    pub lines_total: u64,
    pub warnings: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
    pub cache: CacheCheck,
    pub artifacts: ImageStats,
    pub artifacts_ok: bool,
    pub flash_ready: bool,
}

#[derive(serde::Deserialize)]
pub struct BuildRequest {
    pub task_id: String,
    pub action: String,
    pub config: BuildConfig,
}

struct ActiveTask {
    logs: TaskLogs,
    pending: Option<crate::flash::Pending>,
    programming: bool,
    task_id: String,
    job: Option<Arc<Job>>,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct Tasks {
    next_id: AtomicU64,
    active: Mutex<Option<ActiveTask>>,
    logs: RwLock<HashMap<String, PathBuf>>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

struct Collector {
    seq: AtomicU64,
    ordering: Mutex<()>,
    pending: Mutex<Vec<LogLine>>,
    file: Mutex<Option<BufWriter<File>>>,
    warnings: Mutex<Vec<String>>,
    diagnostics: Mutex<Vec<Diagnostic>>,
    evidence_ok: AtomicBool,
}

impl Collector {
    fn new(file: BufWriter<File>) -> Self {
        Self {
            seq: AtomicU64::new(0),
            ordering: Mutex::new(()),
            pending: Mutex::new(Vec::new()),
            file: Mutex::new(Some(file)),
            warnings: Mutex::new(Vec::new()),
            diagnostics: Mutex::new(Vec::new()),
            evidence_ok: AtomicBool::new(true),
        }
    }

    fn mark_bad(&self, message: &str) {
        self.evidence_ok.store(false, Ordering::SeqCst);
        if let Ok(mut warnings) = self.warnings.lock() {
            if !warnings.iter().any(|existing| existing == message) {
                warnings.push(message.to_string());
            }
        }
    }

    fn push(&self, stream: &'static str, text: String, diag: Option<Diagnostic>) {
        let _order = self.ordering.lock().unwrap_or_else(|e| e.into_inner());
        let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        if let Some(found) = diag.as_ref() {
            if found.severity != "note" {
                if let Ok(mut list) = self.diagnostics.lock() {
                    if list.len() < 200 {
                        list.push(found.clone());
                    }
                }
            }
        }
        {
            if let Ok(mut guard) = self.file.lock() {
                if let Some(writer) = guard.as_mut() {
                    if writeln!(writer, "[{seq}] [{stream}] {text}").is_err() {
                        self.mark_bad("日志写入失败，证据可能不完整");
                    }
                }
            }
        }
        if let Ok(mut pending) = self.pending.lock() {
            pending.push(LogLine {
                seq,
                stream: stream.to_string(),
                text,
                diag,
            });
            if pending.len() > 20_000 {
                let drop_count = pending.len() - 20_000;
                pending.drain(0..drop_count);
                if let Ok(mut warnings) = self.warnings.lock() {
                    let note = "界面日志缓冲已截断，请查看落盘日志文件".to_owned();
                    if !warnings.contains(&note) {
                        warnings.push(note);
                    }
                }
            }
        }
    }

    fn flush_pending(&self, emit: &impl Fn(LogBatch)) {
        let lines = match self.pending.lock() {
            Ok(mut pending) => std::mem::take(&mut *pending),
            Err(_) => return,
        };
        if !lines.is_empty() {
            emit(LogBatch { lines });
        }
    }

    fn flush_file(&self) {
        if let Ok(mut guard) = self.file.lock() {
            if let Some(writer) = guard.as_mut() {
                if writer.flush().is_err() {
                    self.mark_bad("日志刷新失败，证据可能不完整");
                }
            }
        }
    }

    fn finish_file(&self) {
        if let Ok(mut guard) = self.file.lock() {
            if let Some(mut writer) = guard.take() {
                if writer.flush().is_err() {
                    self.mark_bad("日志刷新失败，证据可能不完整");
                }
            }
        }
    }
}

fn spawn_reader<R: Read + Send + 'static>(
    pipe: Option<R>,
    stream: &'static str,
    collector: Arc<Collector>,
    cwd: PathBuf,
    project: Scope,
    source: Option<Scope>,
    closing: Arc<AtomicBool>,
) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let Some(pipe) = pipe else {
            return;
        };
        let mut reader = BufReader::with_capacity(64 * 1024, pipe);
        let mut buffer = Vec::new();
        loop {
            buffer.clear();
            match reader.read_until(b'\n', &mut buffer) {
                Ok(0) => break,
                Ok(_) => {
                    let decoded = String::from_utf8_lossy(&buffer);
                    let text = decoded.trim_end_matches(['\r', '\n']).replace('\u{1b}', "");
                    let diag = build::parse_diagnostic(&text, &cwd, &project, source.as_ref());
                    collector.push(stream, text, diag);
                }
                Err(error) => {
                    if !closing.load(Ordering::SeqCst) {
                        collector.mark_bad(&format!("读取 {stream} 失败：{error}"));
                    }
                    break;
                }
            }
        }
    })
}

#[derive(Serialize)]
pub struct LogPage {
    text: String,
    offset: u64,
    next: Option<u64>,
    size: u64,
}

fn log_page(mut file: File, offset: u64) -> Result<LogPage> {
    const LIMIT: u64 = 512 * 1024;
    let size = file.metadata().map_err(err)?.len();
    if offset > size {
        return Err("日志位置已失效".into());
    }
    file.seek(SeekFrom::Start(offset)).map_err(err)?;
    let mut bytes = Vec::new();
    file.take(LIMIT).read_to_end(&mut bytes).map_err(err)?;
    if offset + (bytes.len() as u64) < size {
        if let Some(i) = bytes.iter().rposition(|&b| b == b'\n') {
            bytes.truncate(i + 1);
        } else if let Err(error) = std::str::from_utf8(&bytes) {
            if error.error_len().is_none() {
                bytes.truncate(error.valid_up_to());
            }
        }
    }
    let end = offset + bytes.len() as u64;
    Ok(LogPage {
        text: String::from_utf8_lossy(&bytes).into_owned(),
        offset,
        next: (end < size && end > offset).then_some(end),
        size,
    })
}

impl Tasks {
    pub fn is_running(&self) -> bool {
        self.active
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
    }

    pub fn reserve(&self, directory: Option<&str>) -> Result<String> {
        let task_id = format!("task-{}", self.next_id.fetch_add(1, Ordering::SeqCst) + 1);
        let logs = TaskLogs::new(directory, &task_id, now_millis())?;
        let mut slot = self.active.lock().map_err(err)?;
        if slot.is_some() {
            return Err("已有任务在运行".into());
        }
        *slot = Some(ActiveTask {
            logs,
            task_id: task_id.clone(),
            job: None,
            pending: None,
            programming: false,
            cancel: Arc::new(AtomicBool::new(false)),
        });
        Ok(task_id)
    }

    pub fn token(&self, id: &str) -> Result<Arc<AtomicBool>> {
        self.active
            .lock()
            .map_err(err)?
            .as_ref()
            .filter(|task| task.task_id == id)
            .map(|task| task.cancel.clone())
            .ok_or("任务已结束".into())
    }

    pub fn release(&self, id: &str) {
        if let Ok(mut slot) = self.active.lock() {
            if slot
                .as_ref()
                .is_some_and(|task| task.task_id == id && task.job.is_none())
            {
                *slot = None;
            }
        }
    }

    pub fn cancel(&self, id: &str) -> Result<()> {
        let guard = self.active.lock().map_err(err)?;
        match guard.as_ref() {
            Some(active) if active.task_id == id => {
                if active.programming {
                    return Err("已开始写入，请等待烧录结束".into());
                }
                active.cancel.store(true, Ordering::SeqCst);
                if let Some(job) = &active.job {
                    job.terminate();
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub fn read_log(&self, task_id: &str, offset: u64) -> Result<LogPage> {
        let path = self
            .logs
            .read()
            .map_err(err)?
            .get(task_id)
            .cloned()
            .ok_or("找不到该任务的日志记录")?;
        log_page(File::open(&path).map_err(err)?, offset)
    }

    pub fn validate(
        &self,
        snapshots: &Snapshots,
        config: &BuildConfig,
        snapshot_id: &str,
        ws: &Workspace,
    ) -> Result<CacheCheck> {
        let project = ws.active_project()?;
        if !ws.is_trusted(&project) {
            return Err("当前工程尚未信任，请先确认信任后再校验构建目录".into());
        }
        let snapshot = snapshots
            .get(snapshot_id)
            .ok_or("环境快照不存在或已过期，请重新探测环境")?;
        if !snapshot.build_ok {
            return Err(snapshot.build_message);
        }
        environment::check_tools(&snapshot)?;
        let resolved = build::prepare(std::path::Path::new(&project.root), config, &snapshot)?;
        Ok(resolved.cache)
    }

    pub fn start(
        &self,
        ws: &Workspace,
        snapshots: &Snapshots,
        request: BuildRequest,
        snapshot_id: &str,
        emit: impl Fn(LogBatch) + Send + 'static,
    ) -> Result<BuildTask> {
        let BuildRequest {
            task_id,
            action,
            config,
        } = request;
        let action = action.as_str();
        if !matches!(action, "build" | "pristine" | "clean" | "flash" | "program") {
            return Err("不支持的构建动作".into());
        }
        let project = ws.active_project()?;
        if !ws.is_trusted(&project) {
            return Err("当前工程尚未信任，请先确认信任后再执行构建".into());
        }
        let snapshot: EnvSnapshot = snapshots
            .get(snapshot_id)
            .ok_or("环境快照不存在或已过期，请重新探测环境")?;
        if !snapshot.build_ok {
            return Err(format!("构建环境未就绪：{}", snapshot.build_message));
        }
        environment::check_tools(&snapshot)?;
        let resolved = build::prepare(std::path::Path::new(&project.root), &config, &snapshot)?;
        if !resolved.cache.ok {
            return Err(format!(
                "构建目录未通过校验，未执行构建：{}",
                resolved.cache.messages.join("；")
            ));
        }
        if action == "clean" && !resolved.cache.clean_allowed {
            return Err("清理仅支持已核验且非空的 IDE 构建目录".into());
        }
        let program = action == "program";
        let (pending, logs) = {
            let mut slot = self.active.lock().map_err(err)?;
            let active = slot
                .as_mut()
                .filter(|a| a.task_id == task_id && a.job.is_none() && !a.programming)
                .ok_or("任务已失效")?;
            (active.pending.take(), active.logs.clone())
        };
        logs.check_output(&resolved.build_dir)?;
        let mut changes = if action == "flash" {
            if !snapshot.flash_ok {
                return Err(snapshot.flash_message.clone());
            }
            Some(crate::flash::Changes::start(
                &resolved,
                &snapshot,
                logs.clone(),
            )?)
        } else {
            None
        };
        let verified = if program {
            Some(
                pending
                    .ok_or("没有本轮已核验的构建，请重新构建")?
                    .consume(&resolved, &config, &snapshot)?,
            )
        } else {
            None
        };
        let board = config.board.trim();
        let app_rel = resolved.app_rel.clone();
        let dir_rel = resolved.dir_rel.clone();
        let mut args_vec: Vec<String> = match action {
            "program" => verified.as_ref().ok_or("缺少烧录凭据")?.args.clone(),
            "build" | "flash" => vec![
                "build".into(),
                "-b".into(),
                board.into(),
                "-d".into(),
                dir_rel.clone(),
                "--pristine=never".into(),
                app_rel.clone(),
            ],
            "pristine" => vec![
                "build".into(),
                "-b".into(),
                board.into(),
                "-d".into(),
                dir_rel.clone(),
                "--pristine=always".into(),
                app_rel.clone(),
            ],
            "clean" => vec![
                "build".into(),
                "-t".into(),
                "clean".into(),
                "-d".into(),
                dir_rel.clone(),
            ],
            _ => unreachable!(),
        };

        if !program && action != "clean" {
            let mut cmake_args = Vec::new();
            if !resolved.cache.exists || resolved.cache.empty || action == "pristine" {
                let ninja = environment::exe(&snapshot, "ninja")?.replace('\\', "/");
                cmake_args.push(format!("-DCMAKE_MAKE_PROGRAM:FILEPATH={ninja}"));
            }
            cmake_args.extend(resolved.params.cmake_args());
            if !cmake_args.is_empty() {
                args_vec.push("--".into());
                args_vec.extend(cmake_args);
            }
        }
        let west_exe = environment::exe(&snapshot, "west")?.to_string();
        let cwd = resolved.project_root.clone();
        let arg_refs: Vec<&str> = args_vec.iter().map(String::as_str).collect();
        let mut command = environment::build_command(&snapshot, &west_exe, &arg_refs, &cwd);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let started_at = now_secs();
        let record_id = if program {
            format!("{task_id}-flash")
        } else {
            task_id.clone()
        };
        let log_file_path = if program { logs.flash } else { logs.build };
        let log_file = {
            let mut file = File::create_new(&log_file_path).map_err(|e| {
                format!(
                    "无法创建日志文件 {}，请检查工作台设置中的日志目录 · {e}",
                    log_file_path.display()
                )
            })?;
            let header = format!(
                    "# Sylph IDE 构建日志\n# task: {task_id}\n# action: {action}\n# config: {}\n# board: {}\n# cwd: {}\n# command: \"{}\" {}\n# started_at: {started_at}\n",
                    config.name,
                    board,
                    cwd.display(),
                    west_exe,
                    args_vec
                        .iter()
                        .map(|arg| format!("\"{arg}\""))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            file.write_all(header.as_bytes())
                .map_err(|e| format!("日志写入失败 {} · {e}", log_file_path.display()))?;
            BufWriter::new(file)
        };
        let log_path_text = log_file_path.display().to_string();
        if let Ok(mut logs) = self.logs.write() {
            if logs.len() >= 60 {
                if let Some(oldest) = logs.keys().next().cloned() {
                    logs.remove(&oldest);
                }
            }
            logs.insert(record_id.clone(), log_file_path);
        }

        let mut active_guard = self.active.lock().map_err(err)?;
        let active = active_guard
            .as_mut()
            .filter(|a| a.task_id == task_id && a.job.is_none())
            .ok_or("构建请求已失效")?;
        let cancel = active.cancel.clone();
        if cancel.load(Ordering::SeqCst) {
            return Err("已取消构建".into());
        }
        // Only quarantine a directory this invocation exclusively created.
        let owned = !resolved.cache.exists;
        if owned {
            if let Some(parent) = resolved.build_dir.parent() {
                fs::create_dir_all(parent).map_err(err)?;
            }
            fs::create_dir(&resolved.build_dir).map_err(err)?;
        }
        if let Some(ready) = &verified {
            ready.check()?;
            if !ws.is_trusted(&project) {
                return Err("工程信任已撤销".into());
            }
        }
        let (mut child, raw_job) =
            job::spawn(&mut command).map_err(|e| format!("启动 west 失败：{e}"))?;
        let job = Arc::new(raw_job);
        active.programming = program;
        active.job = Some(job.clone());
        drop(active_guard);

        let collector = Arc::new(Collector::new(log_file));
        let source_scope = snapshot.paths.get("source").map(|root| Scope {
            root: root.clone(),
            source: true,
        });
        let project_scope = project.clone();
        let closing = Arc::new(AtomicBool::new(false));

        let stdout_thread = spawn_reader(
            child.stdout.take(),
            "stdout",
            collector.clone(),
            cwd.clone(),
            project_scope.clone(),
            source_scope.clone(),
            closing.clone(),
        );
        let stderr_thread = spawn_reader(
            child.stderr.take(),
            "stderr",
            collector.clone(),
            cwd.clone(),
            project_scope,
            source_scope,
            closing.clone(),
        );

        let (done_tx, done_rx) = mpsc::channel::<()>();
        let flusher = {
            let collector = collector.clone();
            std::thread::spawn(move || {
                loop {
                    match done_rx.recv_timeout(Duration::from_millis(50)) {
                        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            collector.flush_pending(&emit);
                            collector.flush_file();
                        }
                    }
                }
                collector.flush_pending(&emit);
                collector.finish_file();
            })
        };

        let status = loop {
            if cancel.load(Ordering::SeqCst) {
                job.terminate();
            }
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => std::thread::sleep(Duration::from_millis(25)),
                Err(error) => {
                    collector.mark_bad(&format!("等待子进程失败：{error}"));
                    job.terminate();
                    let _ = child.wait();
                    break None;
                }
            }
        };
        if cancel.load(Ordering::SeqCst) {
            job.terminate();
        }
        // On Windows, west.exe (a Python launcher) can exit before grandchild tools
        // close inherited pipe handles. Wait briefly for EOF, then terminate the job
        // so reader threads unblock instead of freezing the task.
        let deadline = Instant::now() + Duration::from_secs(2);
        while !(stdout_thread.is_finished() && stderr_thread.is_finished())
            && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(25));
        }
        if !(stdout_thread.is_finished() && stderr_thread.is_finished()) {
            closing.store(true, Ordering::SeqCst);
            job.terminate();
            let deadline = Instant::now() + Duration::from_secs(3);
            while !(stdout_thread.is_finished() && stderr_thread.is_finished())
                && Instant::now() < deadline
            {
                std::thread::sleep(Duration::from_millis(25));
            }
        }
        let _ = done_tx.send(());
        let _ = flusher.join();
        if stdout_thread.is_finished() {
            let _ = stdout_thread.join();
        } else {
            collector.mark_bad("stdout 管道未及时关闭，任务已强制回收");
        }
        if stderr_thread.is_finished() {
            let _ = stderr_thread.join();
        } else {
            collector.mark_bad("stderr 管道未及时关闭，任务已强制回收");
        }

        job.terminate();
        drop(job);
        let exit_code = status.and_then(|value| value.code());
        let mut post_cache = resolved.cache.clone();
        let mut artifacts = ImageStats::default();
        if let Some(ready) = &verified {
            artifacts = ready.image.clone();
        } else if exit_code == Some(0) && !cancel.load(Ordering::SeqCst) && action != "clean" {
            match build::prepare(&resolved.project_root, &config, &snapshot) {
                Ok(post) if post.cache.ok && post.cache.clean_allowed => {
                    post_cache = post.cache;
                    artifacts = build::inspect_image(&resolved.build_dir);
                }
                Ok(post) => {
                    post_cache = post.cache;
                    post_cache.ok = false;
                    post_cache
                        .messages
                        .push("构建后的目录或缓存未通过核验".into());
                }
                Err(error) => {
                    post_cache.ok = false;
                    post_cache.messages.push(error);
                }
            }
        }
        let cancelled = {
            let mut slot = self.active.lock().map_err(err)?;
            let stopped = cancel.load(Ordering::SeqCst);
            if let Some(active) = slot.as_mut() {
                active.job = None;
            }
            stopped
        };
        if cancelled {
            artifacts = ImageStats::default();
        }
        let status_text = if cancelled {
            "cancelled"
        } else if exit_code == Some(0) && post_cache.ok {
            "succeeded"
        } else {
            "failed"
        };
        let artifacts_ok = action != "clean"
            && status_text == "succeeded"
            && artifacts.elf.is_some()
            && artifacts.hex.is_some()
            && artifacts.flash_bytes.is_some()
            && artifacts.notes.is_empty();
        let configured_runner = config.runner.trim();
        let runner_matches = artifacts.runner.as_deref().is_some_and(|r| {
            configured_runner.is_empty() || r.eq_ignore_ascii_case(configured_runner)
        });
        let mut flash_ready = !program
            && artifacts_ok
            && snapshot.flash_ok
            && environment::programmer_current(&snapshot)
            && runner_matches
            && artifacts.runner.as_deref() == Some("stm32cubeprogrammer");
        let mut warnings = collector
            .warnings
            .lock()
            .map(|list| list.clone())
            .unwrap_or_default();
        if let Some(monitor) = changes.take() {
            if flash_ready {
                match crate::flash::Pending::stage(
                    monitor, &resolved, &config, &snapshot, &artifacts,
                ) {
                    Ok(staged) => {
                        let mut slot = self.active.lock().map_err(err)?;
                        let active = slot
                            .as_mut()
                            .filter(|a| a.task_id == task_id)
                            .ok_or("任务已过期")?;
                        active.pending = Some(staged);
                    }
                    Err(e) => {
                        warnings.push(e);
                        flash_ready = false;
                    }
                }
            }
        }
        warnings.extend(post_cache.messages.iter().cloned());
        warnings.extend(artifacts.notes.iter().cloned());
        if owned
            && status_text != "succeeded"
            && (!resolved.build_dir.join("CMakeCache.txt").exists()
                || !resolved.build_dir.join("build.ninja").exists())
        {
            let tmp = resolved.build_dir.with_file_name(format!(
                "{}.incomplete-{}",
                resolved.build_dir.file_name().unwrap().to_string_lossy(),
                now_millis()
            ));
            match fs::rename(&resolved.build_dir, &tmp) {
                Ok(()) => warnings.push(format!(
                    "未完成的构建已保留在 {}，可直接重试",
                    tmp.display()
                )),
                Err(e) => warnings.push(format!("无法保留未完成目录，请换用空目录：{e}")),
            }
        }
        if status_text == "succeeded" && action != "clean" && !artifacts_ok {
            let text = "编译完成，产物核验未通过，不能进入烧录";
            if !warnings.iter().any(|existing| existing == text) {
                warnings.push(text.into());
            }
        }
        if status_text == "succeeded"
            && action != "clean"
            && !configured_runner.is_empty()
            && !runner_matches
        {
            warnings.push(format!(
                "配置的 runner（{configured_runner}）与实际 runners.yaml 不一致"
            ));
        }
        let evidence_complete = collector.evidence_ok.load(Ordering::SeqCst);
        let lines_total = collector.seq.load(Ordering::SeqCst);
        let diagnostics = collector
            .diagnostics
            .lock()
            .map(|list| list.clone())
            .unwrap_or_default();
        let finished_at = now_secs();

        Ok(BuildTask {
            task_id: record_id,
            action: action.to_string(),
            config,
            snapshot_id: snapshot.id.clone(),
            status: status_text.to_string(),
            exit_code,
            started_at,
            finished_at,
            cwd: cwd.display().to_string(),
            exe: west_exe,
            args: args_vec,
            log_path: log_path_text,
            evidence_complete,
            lines_total,
            warnings,
            diagnostics,
            cache: post_cache,
            artifacts,
            artifacts_ok,
            flash_ready,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_preflight_and_isolate_late_requests() {
        let tasks = Tasks::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_str();
        let old = tasks.reserve(path).unwrap();
        assert!(tasks.reserve(path).is_err());
        let cancel = tasks.token(&old).unwrap();
        tasks.cancel(&old).unwrap();
        assert!(cancel.load(Ordering::SeqCst));
        tasks.release(&old);
        let new = tasks.reserve(path).unwrap();
        tasks.cancel(&old).unwrap();
        assert!(!tasks.token(&new).unwrap().load(Ordering::SeqCst));
    }

    #[test]
    fn log_pages_preserve_utf8_past_eight_mib() {
        let mut file = tempfile::tempfile().unwrap();
        let text = "中".repeat(3_000_000) + "\n最后一条";
        file.write_all(text.as_bytes()).unwrap();
        let mut offset = Some(0);
        let mut actual = String::new();
        while let Some(pos) = offset {
            let page = log_page(file.try_clone().unwrap(), pos).unwrap();
            actual.push_str(&page.text);
            offset = page.next;
        }
        assert!(actual == text);
    }
}
