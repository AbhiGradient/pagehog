use std::collections::BTreeMap;

use pagehog_core::ErrorDto;
use pagehog_core::settings;
use pagehog_core::storage::{ClearedHistory, RecentDocument};
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<BTreeMap<String, String>, ErrorDto> {
    settings::load_all(&state.db).map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<BTreeMap<String, String>, ErrorDto> {
    settings::save(&state.db, &key, &value).map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn list_recent_documents(state: State<'_, AppState>) -> Result<Vec<RecentDocument>, ErrorDto> {
    state
        .db
        .list_recent_documents(settings::recent_limit(&state.db))
        .map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn clear_history(state: State<'_, AppState>) -> Result<ClearedHistory, ErrorDto> {
    state.db.clear_history().map_err(|e| e.to_dto())
}
