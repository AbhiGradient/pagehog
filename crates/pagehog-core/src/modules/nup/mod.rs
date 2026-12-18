mod layout;

use std::path::Path;

use serde::Serialize;

pub use layout::{
    NUpConfig, Orientation, PageOrder, PaperSize, ReadingDirection, SlotOrder, build_sheets,
};

use crate::engine::{
    ComposeRequest, EngineRegistry, InspectOptions, Operation, PageSpec, RenderRequest,
    RenderedPage, SourceSpec,
};
use crate::error::{AppError, Result};
use crate::jobs::JobContext;
use crate::safe_output::{OverwritePolicy, SafeOutput, pdf_verifier};

#[derive(Debug, Clone, Serialize)]
pub struct NUpOutcome {
    pub path: String,
    pub sheets: usize,
    pub source_pages: usize,
}

pub fn sheet_count(config: &NUpConfig, page_count: usize) -> Result<usize> {
    let pages: Vec<PageSpec> = (0..page_count)
        .map(|page| PageSpec {
            source: 0,
            page,
            extra_rotation: 0,
        })
        .collect();
    Ok(build_sheets(config, &pages)?.len())
}

pub fn build_sheets_for_tests(config: &NUpConfig, page_count: usize) -> Vec<crate::engine::Sheet> {
    let pages: Vec<PageSpec> = (0..page_count)
        .map(|page| PageSpec {
            source: 0,
            page,
            extra_rotation: 0,
        })
        .collect();
    build_sheets(config, &pages).unwrap_or_default()
}

fn source_pages(registry: &EngineRegistry, source: &SourceSpec) -> Result<Vec<PageSpec>> {
    let info = registry.inspect(
        &source.path,
        &InspectOptions {
            password: source.password.clone(),
        },
    )?;
    Ok((0..info.page_count)
        .map(|page| PageSpec {
            source: 0,
            page,
            extra_rotation: 0,
        })
        .collect())
}

pub fn run(
    registry: &EngineRegistry,
    context: Option<&JobContext>,
    source: &SourceSpec,
    config: &NUpConfig,
    destination: &Path,
    policy: OverwritePolicy,
) -> Result<NUpOutcome> {
    if let Some(context) = context {
        context.progress(0, 3, "Reading document");
    }
    let pages = source_pages(registry, source)?;
    let sheets = build_sheets(config, &pages)?;
    let request = ComposeRequest {
        sources: vec![source.clone()],
        sheets,
        draw_borders: config.draw_borders,
    };
    let mut output = SafeOutput::begin(&[source.path.as_path()], destination, policy)?;
    if let Some(context) = context {
        context.check_cancelled()?;
        context.progress(1, 3, "Placing pages");
    }
    registry.run_with_fallback(Operation::NUp, |backend| {
        backend.compose(&request, output.file_mut())
    })?;
    if let Some(context) = context {
        context.check_cancelled()?;
        context.progress(2, 3, "Verifying");
    }
    let sheet_count = request.sheets.len();
    let path = output.commit(pdf_verifier(registry, Some(sheet_count)))?;
    Ok(NUpOutcome {
        path: path.display().to_string(),
        sheets: sheet_count,
        source_pages: pages.len(),
    })
}

pub fn preview(
    registry: &EngineRegistry,
    temp_dir: &Path,
    source: &SourceSpec,
    config: &NUpConfig,
    sheet_index: usize,
    width_px: u32,
) -> Result<(RenderedPage, usize)> {
    let pages = source_pages(registry, source)?;
    let mut sheets = build_sheets(config, &pages)?;
    let total = sheets.len();
    if sheet_index >= total {
        return Err(AppError::InvalidInput("sheet does not exist".into()));
    }
    let sheet = sheets.swap_remove(sheet_index);
    let request = ComposeRequest {
        sources: vec![source.clone()],
        sheets: vec![sheet],
        draw_borders: config.draw_borders,
    };
    let staged = tempfile::Builder::new()
        .prefix("pagehog-preview-")
        .suffix(".pdf")
        .tempfile_in(temp_dir)?;
    registry.run_with_fallback(Operation::NUp, |backend| {
        backend.compose(&request, &mut staged.reopen()?)
    })?;
    let rendered = registry.run_with_fallback(Operation::RenderPage, |backend| {
        backend.render_page(&RenderRequest {
            source: SourceSpec::new(staged.path()),
            page: 0,
            extra_rotation: 0,
            width_px,
        })
    })?;
    Ok((rendered, total))
}
