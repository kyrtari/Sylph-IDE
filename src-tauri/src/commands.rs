use crate::{
    environment::{self, Check},
    files::{self, Document},
    search::{self, Matches},
    workspace::{self, Entry, Result, Scope, Workspace},
};
use std::{
    collections::BTreeMap,
    sync::{atomic::Ordering, Arc},
};
use tauri::State;

type Shared<'a> = State<'a, Arc<Workspace>>;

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
pub async fn pick_path(file: bool) -> Result<Option<String>> {
    blocking(move || {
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
pub async fn activate_root(state: Shared<'_>, path: String, source: bool) -> Result<Option<Scope>> {
    let ws = state.inner().clone();
    blocking(move || ws.activate(&path, source)).await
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
