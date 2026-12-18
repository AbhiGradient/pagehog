use pagehog_core::engine::InspectOptions;
use pagehog_core::history::SnapshotEdit;
use pagehog_core::modules::document::{
    self, DocumentState, EditCommand, PageHit, SaveRequest, plan_edit,
};
use pagehog_core::safe_output::OverwritePolicy;
use pagehog_core::session::SessionId;
use pagehog_core::{AppError, ErrorDto};
use serde_json::json;
use tauri::ipc::Response;
use tauri::{AppHandle, Manager, State};

use crate::state::AppState;

fn parse_id(id: &str) -> Result<SessionId, ErrorDto> {
    id.parse().map_err(|e: AppError| e.to_dto())
}

fn dto(error: AppError) -> ErrorDto {
    error.to_dto()
}

fn policy(overwrite: bool) -> OverwritePolicy {
    if overwrite {
        OverwritePolicy::ReplaceExisting
    } else {
        OverwritePolicy::Refuse
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> pagehog_core::Result<T> + Send + 'static,
) -> Result<T, ErrorDto> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| dto(AppError::Internal(e.to_string())))?
        .map_err(dto)
}

#[tauri::command]
pub fn session_state(state: State<'_, AppState>, id: String) -> Result<DocumentState, ErrorDto> {
    let id = parse_id(&id)?;
    let sessions = state.lock_sessions().map_err(dto)?;
    let session = sessions.session(id).map_err(dto)?;
    Ok(DocumentState::new(&session.model, session.history.state()))
}

#[tauri::command]
pub async fn edit_session(
    state: State<'_, AppState>,
    id: String,
    command: EditCommand,
) -> Result<DocumentState, ErrorDto> {
    let id = parse_id(&id)?;
    let inserted = match &command {
        EditCommand::InsertPages { path, password, .. } => {
            let registry = state.registry.clone();
            let path = std::path::PathBuf::from(path);
            let options = InspectOptions {
                password: password.clone(),
            };
            Some(blocking(move || registry.inspect(&path, &options)).await?)
        }
        _ => None,
    };
    let mut sessions = state.lock_sessions().map_err(dto)?;
    let (label, next) = {
        let session = sessions.session(id).map_err(dto)?;
        plan_edit(&session.model, command, inserted.as_ref()).map_err(dto)?
    };
    sessions
        .execute(id, Box::new(SnapshotEdit::new(label, next)))
        .map_err(dto)?;
    let session = sessions.session(id).map_err(dto)?;
    Ok(DocumentState::new(&session.model, session.history.state()))
}

#[tauri::command]
pub async fn render_page(
    state: State<'_, AppState>,
    id: String,
    page_id: u64,
    width_px: u32,
) -> Result<Response, ErrorDto> {
    let id = parse_id(&id)?;
    let model = {
        let sessions = state.lock_sessions().map_err(dto)?;
        sessions.session(id).map_err(dto)?.model.clone()
    };
    let registry = state.registry.clone();
    let rendered = blocking(move || document::render(&registry, &model, page_id, width_px)).await?;
    Ok(Response::new(rendered.png))
}

#[tauri::command]
pub async fn search_session(
    state: State<'_, AppState>,
    id: String,
    query: String,
    match_case: bool,
) -> Result<Vec<PageHit>, ErrorDto> {
    let id = parse_id(&id)?;
    let model = {
        let sessions = state.lock_sessions().map_err(dto)?;
        sessions.session(id).map_err(dto)?.model.clone()
    };
    let registry = state.registry.clone();
    blocking(move || document::search(&registry, &model, &query, match_case)).await
}

#[tauri::command]
pub fn save_session(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    destination: String,
    overwrite: bool,
    only_pages: Option<Vec<u64>>,
) -> Result<String, ErrorDto> {
    let session_id = parse_id(&id)?;
    let model = {
        let sessions = state.lock_sessions().map_err(dto)?;
        sessions.session(session_id).map_err(dto)?.model.clone()
    };
    let registry = state.registry.clone();
    let temp_dir = state.paths.temp_dir.clone();
    let extract = only_pages.is_some();
    let job = state
        .jobs
        .submit(if extract { "extract" } else { "save" }, move |context| {
            let destination = std::path::PathBuf::from(destination);
            let result = document::save_model(
                &registry,
                Some(context),
                &model,
                &SaveRequest {
                    destination: &destination,
                    policy: policy(overwrite),
                    only_pages: only_pages.as_deref(),
                    temp_dir: &temp_dir,
                },
            )
            .map(|path| json!({ "path": path.display().to_string() }));
            let app_state = app.state::<AppState>();
            if result.is_ok()
                && !extract
                && let Ok(mut sessions) = app_state.lock_sessions()
            {
                let _ = sessions.mark_saved(session_id);
            }
            app_state.log_operation(if extract { "extract" } else { "save" }, &result);
            result
        });
    Ok(job.to_string())
}
