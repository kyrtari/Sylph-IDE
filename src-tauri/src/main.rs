#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod build;
mod commands;
mod environment;
mod files;
mod flash;
mod image;
mod job;
mod runtime;
mod search;
mod sessions;
mod task_logs;
mod tasks;
#[cfg(test)]
mod tests;
mod workspace;

fn main() {
    tauri::Builder::default()
        .manage(std::sync::Arc::new(workspace::Workspace::default()))
        .manage(std::sync::Arc::new(environment::Snapshots::default()))
        .manage(std::sync::Arc::new(tasks::Tasks::default()))
        .manage(std::sync::Arc::new(sessions::Sessions::default()))
        .invoke_handler(tauri::generate_handler![
            commands::backend_version,
            commands::open_terminal,
            commands::serial_ports,
            commands::open_serial,
            commands::session_input,
            commands::terminal_size,
            commands::close_session,
            commands::export_serial,
            commands::pick_path,
            commands::default_log_directory,
            commands::check_log_directory,
            commands::activate_root,
            commands::list_directory,
            commands::read_document,
            commands::write_document,
            commands::manage_entry,
            commands::check_environment,
            commands::set_trust,
            commands::probe_environment,
            commands::validate_build_config,
            commands::begin_build,
            commands::finish_build,
            commands::start_build,
            commands::cancel_build,
            commands::read_build_log,
            commands::cancel_search,
            commands::search_files
        ])
        .build(tauri::generate_context!())
        .expect("无法启动 Sylph IDE")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                use tauri::Manager;
                app.state::<std::sync::Arc<sessions::Sessions>>().shutdown();
            }
        });
}
