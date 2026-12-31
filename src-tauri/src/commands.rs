use crate::{
    build::{BuildConfig, CacheCheck},
    discovery::{self, Discovery, KnownProfile},
    environment::{self, Check, EnvSnapshot, Snapshots},
    files::{self, Document},
    search::{self, Matches},
    sessions::{self, Emit, Input, Sessions},
    tasks::{BuildTask, LogBatch, Tasks},
    workspace::{self, Entry, Result, Scope, Workspace},
};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::{atomic::Ordering, Arc},
};
use tauri::State;

type Shared<'a> = State<'a, Arc<Workspace>>;
type Language<'a> = State<'a, Arc<crate::clangd::Service>>;

// Serialize attachment with build reservation and workspace invalidation.
pub type DebugGate = Arc<std::sync::Mutex<crate::debugger::Service>>;
type DebugState<'a> = State<'a, DebugGate>;

#[tauri::command]
pub async fn start_debug(
    state: Shared<'_>,
    debug: DebugState<'_>,
    tasks: State<'_, Arc<Tasks>>,
    id: String,
    context: crate::insights::Context,
    port: u16,
    channel: tauri::ipc::Channel<serde_json::Value>,
) -> Result<()> {
    let (ws, gate, tasks) = (
        state.inner().clone(),
        debug.inner().clone(),
        tasks.inner().clone(),
    );
    blocking(move || {
        let service = gate.lock().map_err(workspace::err)?;
        if tasks.is_running() {
            return Err("请等待构建或烧录结束".into());
        }
        service.start(&ws, id, context, port, move |event| {
            channel.send(event).is_ok()
        })
    })
    .await
}

#[tauri::command]
pub async fn debug_action(
    state: Shared<'_>,
    debug: DebugState<'_>,
    id: String,
    action: crate::debugger::Action,
) -> Result<()> {
    let (ws, gate) = (state.inner().clone(), debug.inner().clone());
    blocking(move || {
        gate.lock()
            .map_err(workspace::err)?
            .action(&ws, &id, action)
    })
    .await
}

#[tauri::command]
pub async fn stop_debug(debug: DebugState<'_>, id: String) -> Result<String> {
    let gate = debug.inner().clone();
    blocking(move || Ok(gate.lock().map_err(workspace::err)?.stop(Some(&id)))).await
}

#[tauri::command]
pub async fn inspect_build(
    state: Shared<'_>,
    context: crate::insights::Context,
    tool: String,
) -> Result<serde_json::Value> {
    let ws = state.inner().clone();
    blocking(move || crate::insights::read(&ws, context, &tool)).await
}

#[tauri::command]
pub async fn start_language(
    store: State<'_, crate::storage::Store>,
    background: bool,
    state: Shared<'_>,
    service: Language<'_>,
    id: String,
    context: crate::insights::Context,
    channel: tauri::ipc::Channel<serde_json::Value>,
) -> Result<()> {
    let ws = state.inner().clone();
    let language = service.inner().clone();
    let base = store.0.lock().map_err(workspace::err)?.cache()?;
    blocking(move || {
        language.start(&ws, id, context, &base, background, move |value| {
            channel.send(value).is_ok()
        })
    })
    .await
}
#[tauri::command]
pub fn language_message(
    state: Shared<'_>,
    service: Language<'_>,
    id: String,
    message: serde_json::Value,
) -> Result<()> {
    service.send(&state, &id, message)
}
#[tauri::command]
pub fn stop_language(service: Language<'_>, id: String) {
    service.stop(Some(&id));
}

async fn blocking<T: Send + 'static>(op: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(op)
        .await
        .map_err(workspace::err)?
}

#[tauri::command]
pub fn backend_version() -> &'static str {
    crate::runtime::version()
}

#[tauri::command]
pub async fn load_settings(store: State<'_, crate::storage::Store>) -> Result<serde_json::Value> {
    store.0.lock().map_err(workspace::err)?.snapshot()
}

#[tauri::command]
pub async fn save_setting(
    store: State<'_, crate::storage::Store>,
    key: String,
    value: serde_json::Value,
) -> Result<()> {
    store.0.lock().map_err(workspace::err)?.update(&key, value)
}

#[tauri::command]
pub async fn migrate_settings(
    window: tauri::WebviewWindow,
    legacy: Option<serde_json::Value>,
    error: Option<String>,
) -> Result<()> {
    use tauri::Manager;
    if window.label() != "migration" {
        return Err("仅允许首次升级时导入".into());
    }
    let result = crate::storage::migrate(
        window.app_handle(),
        legacy.ok_or_else(|| error.unwrap_or_default()),
    );
    if let Err(e) = result {
        crate::storage::alert(&e);
        window.app_handle().exit(1);
    }
    window.destroy().map_err(workspace::err)
}

#[tauri::command]
pub async fn check_cache_directory(path: String) -> Result<String> {
    blocking(move || {
        Ok(crate::cache::validate(Path::new(path.trim()))?
            .display()
            .to_string())
    })
    .await
}

#[tauri::command]
pub async fn cache_usage(store: State<'_, crate::storage::Store>) -> Result<(u64, u64)> {
    let base = store.0.lock().map_err(workspace::err)?.cache()?;
    blocking(move || crate::cache::measure(&base)).await
}

#[tauri::command]
pub async fn clear_cache(
    window: tauri::WebviewWindow,
    store: State<'_, crate::storage::Store>,
    service: Language<'_>,
) -> Result<bool> {
    let (base, web) = {
        let settings = store.0.lock().map_err(workspace::err)?;
        let base = settings.cache()?;
        let web = settings.owns_web_cache(&base);
        (base, web)
    };
    let service = service.inner().clone();
    blocking(move || service.clear(&base)).await?;
    if web {
        window.clear_all_browsing_data().map_err(workspace::err)?;
    }
    Ok(web)
}

#[tauri::command]
pub async fn check_log_directory(path: String) -> Result<String> {
    blocking(move || crate::task_logs::validate(&path)).await
}

// Desktop tests cannot drive the native dialog; they queue one path in the test profile.
fn queued_pick() -> Option<Option<String>> {
    let root = std::env::var_os("SYLPH_TEST_ROOT")?;
    let root = std::path::PathBuf::from(root);
    if !root.is_absolute() {
        return None;
    }
    let queue = root.join("pick-path.txt");
    let value = std::fs::read_to_string(&queue).unwrap_or_default();
    let _ = std::fs::remove_file(&queue);
    let value = value.trim().to_string();
    Some((!value.is_empty()).then_some(value))
}

#[tauri::command]
pub async fn pick_path(file: bool) -> Result<Option<String>> {
    blocking(move || {
        if let Some(selected) = queued_pick() {
            return Ok(selected);
        }
        let dialog = rfd::FileDialog::new();
        let selected = if file {
            dialog.add_filter("可执行文件", &["exe"]).pick_file()
        } else {
            dialog.pick_folder()
        };
        Ok(selected.map(|p| p.display().to_string()))
    })
    .await
}

#[tauri::command]
pub async fn activate_root(
    debug: DebugState<'_>,
    service: Language<'_>,
    sessions: State<'_, Arc<Sessions>>,
    state: Shared<'_>,
    tasks: State<'_, Arc<Tasks>>,
    path: String,
    source: bool,
) -> Result<Option<Scope>> {
    if tasks.is_running() {
        return Err("构建任务进行中，请先停止或等待完成后再切换工程或源码目录".into());
    }
    let ws = state.inner().clone();
    let io = sessions.inner().clone();
    let language = service.inner().clone();
    let gate = debug.inner().clone();
    let tasks = tasks.inner().clone();
    blocking(move || {
        let debugger = gate.lock().map_err(workspace::err)?;
        if tasks.is_running() {
            return Err("构建任务进行中".into());
        }
        let result = ws.activate(&path, source)?;
        debugger.stop(None);
        drop(debugger);
        if !source {
            language.stop(None);
            io.shutdown();
        }
        Ok(result)
    })
    .await
}

#[tauri::command]
pub async fn list_directory(state: Shared<'_>, scope: Scope, path: String) -> Result<Vec<Entry>> {
    let ws = state.inner().clone();
    blocking(move || workspace::list(&ws.resolve(&scope, &path, false)?)).await
}

#[tauri::command]
pub async fn read_document(state: Shared<'_>, scope: Scope, path: String) -> Result<Document> {
    let ws = state.inner().clone();
    blocking(move || files::read(&ws.resolve(&scope, &path, false)?)).await
}

#[tauri::command]
pub async fn write_document(
    state: Shared<'_>,
    scope: Scope,
    path: String,
    version: String,
    text: String,
    bom: bool,
) -> Result<String> {
    let ws = state.inner().clone();
    blocking(move || files::save(&ws, &scope, &path, &version, &text, bom)).await
}

#[tauri::command]
pub async fn manage_entry(
    state: Shared<'_>,
    scope: Scope,
    action: String,
    path: String,
    to: String,
) -> Result<()> {
    let ws = state.inner().clone();
    blocking(move || workspace::mutate(&ws, &scope, &action, &path, &to)).await
}

#[tauri::command]
pub async fn check_environment(input: BTreeMap<String, String>) -> Result<BTreeMap<String, Check>> {
    blocking(move || Ok(environment::validate(input))).await
}

// Read-only: inspects environment variables and files without spawning tools or
// requiring trust, so suggestions can be shown before the user applies anything.
#[tauri::command]
pub async fn discover_environment(
    state: Shared<'_>,
    profiles: Vec<KnownProfile>,
) -> Result<Discovery> {
    let project = state
        .inner()
        .active_project()
        .ok()
        .map(|scope| std::path::PathBuf::from(scope.root));
    blocking(move || {
        let env = discovery::system_env();
        Ok(discovery::discover(project.as_deref(), &env, &profiles))
    })
    .await
}

#[tauri::command]
pub async fn set_trust(
    debug: DebugState<'_>,
    service: Language<'_>,
    state: Shared<'_>,
    sessions: State<'_, Arc<Sessions>>,
    root: String,
    trusted: bool,
) -> Result<()> {
    let gate = debug.inner().clone();
    let ws = state.inner().clone();
    blocking(move || {
        let debugger = gate.lock().map_err(workspace::err)?;
        ws.set_trusted(&root, trusted)?;
        if !trusted {
            debugger.stop(None);
        }
        Ok(())
    })
    .await?;
    if !trusted {
        service.stop(None);
        let io = sessions.inner().clone();
        blocking(move || {
            io.shutdown();
            Ok(())
        })
        .await?;
    }
    Ok(())
}

type IoState<'a> = State<'a, Arc<Sessions>>;
fn stream(channel: tauri::ipc::Channel<sessions::Event>) -> Emit {
    Box::new(move |ev| channel.send(ev).is_ok())
}

#[derive(serde::Deserialize)]
pub struct TerminalOptions {
    id: String,
    cols: u16,
    rows: u16,
    snapshot: Option<String>,
    root: String,
}

#[tauri::command]
pub async fn open_terminal(
    state: Shared<'_>,
    sessions: IoState<'_>,
    snapshots: State<'_, Arc<Snapshots>>,
    options: TerminalOptions,
    progress: tauri::ipc::Channel<sessions::Event>,
) -> Result<()> {
    let ws = state.inner().clone();
    let io = sessions.inner().clone();
    let snapshot = options
        .snapshot
        .map(|id| snapshots.get(&id).ok_or("环境快照已过期，请重新探测"))
        .transpose()?;
    blocking(move || {
        let project = ws
            .trusted_project()
            .filter(|p| p.root == options.root)
            .ok_or("请先信任当前工程")?;
        if let Some(env) = &snapshot {
            if !env.build_ok {
                return Err(env.build_message.clone());
            }
            environment::check_tools(env)?;
        }
        sessions::terminal(
            &io.terminal,
            options.id,
            Path::new(&project.root),
            snapshot.as_ref(),
            options.cols,
            options.rows,
            stream(progress),
        )?;
        if !ws.is_trusted(&project) {
            io.terminal.close(None);
            return Err("工程已切换".into());
        }
        Ok(())
    })
    .await
}
#[tauri::command]
pub async fn serial_ports() -> Result<Vec<sessions::Port>> {
    blocking(sessions::ports).await
}
#[tauri::command]
pub async fn open_serial(
    state: Shared<'_>,
    sessions: IoState<'_>,
    id: String,
    port: String,
    baud: u32,
    progress: tauri::ipc::Channel<sessions::Event>,
) -> Result<()> {
    let io = sessions.inner().clone();
    let ws = state.inner().clone();
    let root = ws.active_project().ok();
    blocking(move || {
        sessions::serial(&io.serial, id, port, baud, stream(progress))?;
        if root != ws.active_project().ok() {
            io.serial.close(None);
            return Err("工程已切换".into());
        }
        Ok(())
    })
    .await
}
#[tauri::command]
pub fn session_input(sessions: IoState<'_>, kind: String, id: String, text: String) -> Result<()> {
    if text.len() > 64 * 1024 {
        return Err("单次输入不能超过 64 KiB".into());
    }
    sessions
        .slot(&kind)?
        .send(&id, Input::Write(text.into_bytes()))
}
#[tauri::command]
pub fn terminal_size(sessions: IoState<'_>, id: String, cols: u16, rows: u16) -> Result<()> {
    sessions.terminal.send(&id, Input::Resize(cols, rows))
}
#[tauri::command]
pub async fn close_session(sessions: IoState<'_>, kind: String, id: String) -> Result<()> {
    let io = sessions.inner().clone();
    blocking(move || {
        io.slot(&kind)?.close(Some(&id));
        Ok(())
    })
    .await
}
#[tauri::command]
pub async fn export_serial(text: String) -> Result<Option<String>> {
    blocking(move || sessions::export(text)).await
}

#[tauri::command]
pub async fn probe_environment(
    tasks: State<'_, Arc<Tasks>>,
    task_id: Option<String>,
    state: Shared<'_>,
    snapshots: State<'_, Arc<Snapshots>>,
    input: BTreeMap<String, String>,
) -> Result<EnvSnapshot> {
    let ws = state.inner().clone();
    let store = snapshots.inner().clone();
    let cancel = match task_id {
        Some(id) => tasks.token(&id)?,
        None => Arc::default(),
    };
    blocking(move || {
        let project = ws
            .trusted_project()
            .ok_or_else(|| "当前工程尚未信任，请先确认信任后再执行工具探测".to_string())?;
        let snapshot = environment::probe(&input, Some(Path::new(&project.root)), &cancel);
        if cancel.load(Ordering::SeqCst) {
            return Err("探测已取消".into());
        }
        Ok(store.store(snapshot))
    })
    .await
}

#[tauri::command]
pub async fn validate_build_config(
    state: Shared<'_>,
    snapshots: State<'_, Arc<Snapshots>>,
    tasks: State<'_, Arc<Tasks>>,
    config: BuildConfig,
    snapshot_id: String,
) -> Result<CacheCheck> {
    let ws = state.inner().clone();
    let snaps = snapshots.inner().clone();
    let task_state = tasks.inner().clone();
    blocking(move || task_state.validate(&snaps, &config, &snapshot_id, &ws)).await
}

#[tauri::command]
pub async fn begin_build(
    debug: DebugState<'_>,
    state: Shared<'_>,
    tasks: State<'_, Arc<Tasks>>,
    log_directory: Option<String>,
) -> Result<String> {
    let gate = debug.inner().clone();
    let ws = state.inner().clone();
    let tasks = tasks.inner().clone();
    blocking(move || {
        let debugger = gate.lock().map_err(workspace::err)?;
        ws.trusted_project().ok_or("请先信任工程")?;
        if debugger.active() {
            return Err("请先停止调试".into());
        }
        tasks.reserve(log_directory.as_deref())
    })
    .await
}

#[tauri::command]
pub fn finish_build(tasks: State<'_, Arc<Tasks>>, task_id: String) {
    tasks.release(&task_id);
}

#[tauri::command]
pub async fn start_build(
    state: Shared<'_>,
    snapshots: State<'_, Arc<Snapshots>>,
    tasks: State<'_, Arc<Tasks>>,
    request: crate::tasks::BuildRequest,
    snapshot_id: String,
    progress: tauri::ipc::Channel<LogBatch>,
) -> Result<BuildTask> {
    let ws = state.inner().clone();
    let snaps = snapshots.inner().clone();
    let task_state = tasks.inner().clone();
    blocking(move || {
        task_state.start(&ws, &snaps, request, &snapshot_id, move |batch| {
            let _ = progress.send(batch);
        })
    })
    .await
}

#[tauri::command]
pub fn cancel_build(tasks: State<'_, Arc<Tasks>>, task_id: String) -> Result<()> {
    tasks.cancel(&task_id)
}

#[tauri::command]
pub async fn read_build_log(
    tasks: State<'_, Arc<Tasks>>,
    task_id: String,
    offset: u64,
) -> Result<crate::tasks::LogPage> {
    let task_state = tasks.inner().clone();
    blocking(move || task_state.read_log(&task_id, offset)).await
}

#[tauri::command]
pub fn cancel_search(state: Shared<'_>) -> u64 {
    state.search.fetch_add(1, Ordering::SeqCst) + 1
}

#[tauri::command]
pub async fn search_files(
    state: Shared<'_>,
    scope: Scope,
    ticket: u64,
    query: String,
    names: bool,
    exclude: Vec<String>,
    progress: tauri::ipc::Channel<Vec<search::Hit>>,
) -> Result<Matches> {
    let ws = state.inner().clone();
    blocking(move || {
        search::search(&ws, &scope, ticket, &query, names, &exclude, |batch| {
            let _ = progress.send(batch.to_vec());
        })
    })
    .await
}
