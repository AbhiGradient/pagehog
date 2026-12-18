use pagehog_core::ErrorDto;
use pagehog_core::engine::BackendDescription;
use serde::Serialize;
use tauri::State;

use crate::state::AppState;

#[derive(Serialize)]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
    data_dir: String,
    log_dir: String,
    schema_version: usize,
    engines: Vec<BackendDescription>,
}

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> Result<AppInfo, ErrorDto> {
    Ok(AppInfo {
        name: pagehog_core::APP_NAME,
        version: pagehog_core::APP_VERSION,
        data_dir: state.paths.data_dir.display().to_string(),
        log_dir: state.paths.log_dir.display().to_string(),
        schema_version: state.db.schema_version().map_err(|e| e.to_dto())?,
        engines: state.registry.describe(),
    })
}
