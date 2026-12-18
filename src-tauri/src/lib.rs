mod commands;
mod state;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = state::AppState::initialize(app.handle().clone())
                .map_err(|error| Box::<dyn std::error::Error>::from(error.to_string()))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::jobs::cancel_job,
            commands::settings::get_settings,
            commands::settings::set_setting,
            commands::settings::list_recent_documents,
            commands::settings::clear_history,
            commands::sessions::open_session,
            commands::sessions::close_session,
            commands::sessions::activate_session,
            commands::sessions::move_session,
            commands::sessions::list_sessions,
            commands::sessions::undo_session,
            commands::sessions::redo_session,
            commands::documents::session_state,
            commands::documents::edit_session,
            commands::documents::render_page,
            commands::documents::search_session,
            commands::documents::save_session,
            commands::tools::check_files,
            commands::tools::start_merge,
            commands::tools::nup_sheet_count,
            commands::tools::nup_preview,
            commands::tools::start_nup,
        ])
        .run(tauri::generate_context!())
        .expect("Pagehog failed to start");
}
