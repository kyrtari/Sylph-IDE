#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod environment;
mod files;
mod runtime;
mod search;
#[cfg(test)]
mod tests;
mod workspace;

fn main() {
    tauri::Builder::default()
        .manage(std::sync::Arc::new(workspace::Workspace::default()))
        .invoke_handler(tauri::generate_handler![
            commands::backend_version,
            commands::pick_path,
            commands::activate_root,
            commands::list_directory,
            commands::read_document,
            commands::write_document,
            commands::manage_entry,
            commands::check_environment,
            commands::cancel_search,
            commands::search_files
        ])
        .run(tauri::generate_context!())
        .expect("无法启动 Sylph IDE");
}
