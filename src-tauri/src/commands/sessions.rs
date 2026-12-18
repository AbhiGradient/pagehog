use std::path::PathBuf;

use pagehog_core::engine::InspectOptions;
use pagehog_core::history::HistoryState;
use pagehog_core::session::{DocumentModel, SessionId, SessionSummary};
use pagehog_core::{AppError, ErrorDto};
use tauri::State;

use crate::state::AppState;

fn parse_id(id: &str) -> Result<SessionId, ErrorDto> {
    id.parse().map_err(|e: AppError| e.to_dto())
}

#[tauri::command]
pub async fn open_session(
    state: State<'_, AppState>,
    path: String,
    password: Option<String>,
) -> Result<SessionSummary, ErrorDto> {
    let path = PathBuf::from(path);
    let registry = state.registry.clone();
    let inspect_path = path.clone();
    let inspect_password = password.clone();
    let info = tauri::async_runtime::spawn_blocking(move || {
        registry.inspect(
            &inspect_path,
            &InspectOptions {
                password: inspect_password,
            },
        )
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()).to_dto())?
    .map_err(|e| e.to_dto())?;

    let model = DocumentModel::from_info(&path, password, &info);
    if let Err(error) = state
        .db
        .record_recent_document(&path.display().to_string(), info.page_count)
    {
        tracing::warn!(%error, "could not record recent document");
    }
    let mut sessions = state.lock_sessions().map_err(|e| e.to_dto())?;
    let id = sessions.open(path, info, model);
    sessions
        .list_with(|model| Some(model.pages.len()))
        .into_iter()
        .find(|summary| summary.id == id)
        .ok_or_else(|| AppError::Internal("session vanished".into()).to_dto())
}

#[tauri::command]
pub fn close_session(state: State<'_, AppState>, id: String, force: bool) -> Result<(), ErrorDto> {
    let id = parse_id(&id)?;
    state
        .lock_sessions()
        .and_then(|mut sessions| sessions.close(id, force))
        .map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn activate_session(state: State<'_, AppState>, id: String) -> Result<(), ErrorDto> {
    let id = parse_id(&id)?;
    state
        .lock_sessions()
        .and_then(|mut sessions| sessions.activate(id))
        .map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn move_session(state: State<'_, AppState>, id: String, index: usize) -> Result<(), ErrorDto> {
    let id = parse_id(&id)?;
    state
        .lock_sessions()
        .and_then(|mut sessions| sessions.move_session(id, index))
        .map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn list_sessions(state: State<'_, AppState>) -> Result<Vec<SessionSummary>, ErrorDto> {
    state
        .lock_sessions()
        .map(|sessions| sessions.list_with(|model| Some(model.pages.len())))
        .map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn undo_session(state: State<'_, AppState>, id: String) -> Result<HistoryState, ErrorDto> {
    let id = parse_id(&id)?;
    state
        .lock_sessions()
        .and_then(|mut sessions| sessions.undo(id))
        .map_err(|e| e.to_dto())
}

#[tauri::command]
pub fn redo_session(state: State<'_, AppState>, id: String) -> Result<HistoryState, ErrorDto> {
    let id = parse_id(&id)?;
    state
        .lock_sessions()
        .and_then(|mut sessions| sessions.redo(id))
        .map_err(|e| e.to_dto())
}
