#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod build;
mod build_symbols;
mod cache;
mod clangd;
mod commands;
mod debugger;
mod discovery;
mod environment;
mod files;
mod flash;
mod image;
mod insights;
mod job;
mod runtime;
mod search;
mod sessions;
mod storage;
mod task_logs;
mod tasks;
#[cfg(test)]
mod tests;
mod workspace;

fn main() {
    tauri::Builder::default()
        .manage(std::sync::Arc::new(workspace::Workspace::default()))
        .manage(std::sync::Arc::new(clangd::Service::default()))
        .manage(commands::DebugGate::default())
        .manage(std::sync::Arc::new(environment::Snapshots::default()))
        .manage(std::sync::Arc::new(tasks::Tasks::default()))
        .manage(std::sync::Arc::new(sessions::Sessions::default()))
        .setup(|app| {
            if let Err(message) = storage::setup(app.handle()) {
                storage::alert(&message);
                app.handle().exit(1);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::backend_version,
            commands::inspect_build,
            commands::start_debug,
            commands::debug_action,
            commands::stop_debug,
            commands::start_language,
            commands::language_message,
            commands::stop_language,
            commands::open_terminal,
            commands::serial_ports,
            commands::open_serial,
            commands::session_input,
            commands::terminal_size,
            commands::close_session,
            commands::export_serial,
            commands::pick_path,
            commands::load_settings,
            commands::save_setting,
            commands::migrate_settings,
            commands::cache_usage,
            commands::clear_cache,
            commands::check_cache_directory,
            commands::check_log_directory,
            commands::activate_root,
            commands::list_directory,
            commands::read_document,
            commands::write_document,
            commands::manage_entry,
            commands::check_environment,
            commands::discover_environment,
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
                if let Ok(debug) = app.state::<commands::DebugGate>().lock() {
                    debug.stop(None);
                }
                app.state::<std::sync::Arc<clangd::Service>>().stop(None);
                app.state::<std::sync::Arc<sessions::Sessions>>().shutdown();
            }
        });
}
