use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::engine::{AssembleRequest, EngineRegistry, Operation};
use crate::error::{AppError, Result};
use crate::jobs::JobContext;
use crate::model::Annotation;
use crate::safe_output::{OverwritePolicy, SafeOutput, pdf_verifier};
use crate::session::{DocumentModel, PageRef};

pub struct SaveRequest<'a> {
    pub destination: &'a Path,
    pub policy: OverwritePolicy,
    pub only_pages: Option<&'a [u64]>,
    pub temp_dir: &'a Path,
}

fn selected_pages(model: &DocumentModel, only: Option<&[u64]>) -> Result<Vec<PageRef>> {
    match only {
        None => Ok(model.pages.clone()),
        Some(ids) => {
            if ids.is_empty() {
                return Err(AppError::InvalidInput("no pages selected".into()));
            }
            let mut pages = Vec::new();
            for page in &model.pages {
                if ids.contains(&page.id) {
                    pages.push(*page);
                }
            }
            if pages.is_empty() {
                return Err(AppError::NotFound("selected pages".into()));
            }
            Ok(pages)
        }
    }
}

fn positional_annotations(model: &DocumentModel, pages: &[PageRef]) -> Vec<Annotation> {
    let positions: HashMap<u64, u64> = pages
        .iter()
        .enumerate()
        .map(|(index, page)| (page.id, index as u64))
        .collect();
    model
        .annotations
        .iter()
        .filter_map(|annotation| {
            positions.get(&annotation.page).map(|position| {
                let mut positioned = annotation.clone();
                positioned.page = *position;
                positioned
            })
        })
        .collect()
}

fn is_pristine_single_source(model: &DocumentModel, pages: &[PageRef]) -> bool {
    model.sources.len() == 1
        && model.sources[0].password.is_none()
        && pages.len() == model.sources[0].pages.len()
        && pages
            .iter()
            .enumerate()
            .all(|(index, page)| page.page == index && page.extra_rotation == 0)
}

pub fn save_model(
    registry: &EngineRegistry,
    context: Option<&JobContext>,
    model: &DocumentModel,
    request: &SaveRequest<'_>,
) -> Result<PathBuf> {
    let pages = selected_pages(model, request.only_pages)?;
    let annotations = positional_annotations(model, &pages);
    let sources: Vec<PathBuf> = model.sources.iter().map(|s| s.path.clone()).collect();
    let source_refs: Vec<&Path> = sources.iter().map(PathBuf::as_path).collect();
    let progress = |done: u64, message: &str| {
        if let Some(context) = context {
            context.progress(done, 3, message);
        }
    };
    let check = || context.map_or(Ok(()), JobContext::check_cancelled);

    check()?;
    let mut output = SafeOutput::begin(&source_refs, request.destination, request.policy)?;
    if annotations.is_empty() || !is_pristine_single_source(model, &pages) {
        progress(1, "Writing pages");
        let assemble = AssembleRequest {
            sources: model.source_specs(),
            pages: model.page_specs(&pages),
        };
        if annotations.is_empty() {
            registry.run_with_fallback(Operation::Merge, |backend| {
                backend.assemble(&assemble, output.file_mut())
            })?;
        } else {
            let staged = tempfile::Builder::new()
                .prefix("pagehog-stage-")
                .suffix(".pdf")
                .tempfile_in(request.temp_dir)?;
            registry.run_with_fallback(Operation::Merge, |backend| {
                backend.assemble(&assemble, &mut staged.reopen()?)
            })?;
            check()?;
            progress(2, "Adding annotations");
            registry.run_with_fallback(Operation::WriteAnnotations, |backend| {
                backend.write_annotations(staged.path(), &annotations, output.file_mut())
            })?;
        }
    } else {
        progress(2, "Adding annotations");
        registry.run_with_fallback(Operation::WriteAnnotations, |backend| {
            backend.write_annotations(&model.sources[0].path, &annotations, output.file_mut())
        })?;
    }
    check()?;
    progress(3, "Verifying");
    output.commit(pdf_verifier(registry, Some(pages.len())))
}
