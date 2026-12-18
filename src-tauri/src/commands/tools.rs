use pagehog_core::engine::SourceSpec;
use pagehog_core::modules::merger::{self, FileCheck};
use pagehog_core::modules::nup::{self, NUpConfig};
use pagehog_core::safe_output::OverwritePolicy;
use pagehog_core::{AppError, ErrorDto};
use serde_json::json;
use tauri::ipc::Response;
use tauri::{AppHandle, Manager, State};

use crate::state::AppState;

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
pub async fn check_files(
    state: State<'_, AppState>,
    sources: Vec<SourceSpec>,
) -> Result<Vec<FileCheck>, ErrorDto> {
    let registry = state.registry.clone();
    blocking(move || Ok(merger::check_files(&registry, &sources))).await
}

#[tauri::command]
pub fn start_merge(
    app: AppHandle,
    state: State<'_, AppState>,
    sources: Vec<SourceSpec>,
    destination: String,
    overwrite: bool,
) -> Result<String, ErrorDto> {
    let registry = state.registry.clone();
    let job = state.jobs.submit("merge", move |context| {
        let result = merger::merge(
            &registry,
            Some(context),
            &sources,
            std::path::Path::new(&destination),
            policy(overwrite),
        )
        .map(|outcome| json!(outcome));
        app.state::<AppState>().log_operation("merge", &result);
        result
    });
    Ok(job.to_string())
}

#[tauri::command]
pub async fn nup_sheet_count(
    state: State<'_, AppState>,
    source: SourceSpec,
    config: NUpConfig,
) -> Result<usize, ErrorDto> {
    let registry = state.registry.clone();
    blocking(move || {
        let info = registry.inspect(
            &source.path,
            &pagehog_core::engine::InspectOptions {
                password: source.password.clone(),
            },
        )?;
        let (_, total) = (0, nup::sheet_count(&config, info.page_count)?);
        Ok(total)
    })
    .await
}

#[tauri::command]
pub async fn nup_preview(
    state: State<'_, AppState>,
    source: SourceSpec,
    config: NUpConfig,
    sheet: usize,
    width_px: u32,
) -> Result<Response, ErrorDto> {
    let registry = state.registry.clone();
    let temp_dir = state.paths.temp_dir.clone();
    let (rendered, _) =
        blocking(move || nup::preview(&registry, &temp_dir, &source, &config, sheet, width_px))
            .await?;
    Ok(Response::new(rendered.png))
}

#[tauri::command]
pub fn start_nup(
    app: AppHandle,
    state: State<'_, AppState>,
    source: SourceSpec,
    config: NUpConfig,
    destination: String,
    overwrite: bool,
) -> Result<String, ErrorDto> {
    let registry = state.registry.clone();
    let job = state.jobs.submit("nup", move |context| {
        let result = nup::run(
            &registry,
            Some(context),
            &source,
            &config,
            std::path::Path::new(&destination),
            policy(overwrite),
        )
        .map(|outcome| json!(outcome));
        app.state::<AppState>().log_operation("nup", &result);
        result
    });
    Ok(job.to_string())
}
