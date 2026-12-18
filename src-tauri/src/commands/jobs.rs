use pagehog_core::jobs::JobId;
use pagehog_core::{AppError, ErrorDto};
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn cancel_job(state: State<'_, AppState>, id: String) -> Result<bool, ErrorDto> {
    let id: JobId = id.parse().map_err(|e: AppError| e.to_dto())?;
    Ok(state.jobs.cancel(id))
}
