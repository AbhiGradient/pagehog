use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::engine::{
    AssembleRequest, EngineRegistry, InspectOptions, Operation, PageSpec, SourceSpec,
};
use crate::error::{AppError, ErrorDto, Result};
use crate::jobs::JobContext;
use crate::safe_output::{OverwritePolicy, SafeOutput, pdf_verifier};

#[derive(Debug, Clone, Serialize)]
pub struct FileCheck {
    pub path: String,
    pub page_count: usize,
    pub error: Option<ErrorDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MergeOutcome {
    pub path: String,
    pub pages: usize,
    pub files: usize,
}

pub fn check_files(registry: &EngineRegistry, sources: &[SourceSpec]) -> Vec<FileCheck> {
    sources
        .iter()
        .map(|source| {
            let result = registry.inspect(
                &source.path,
                &InspectOptions {
                    password: source.password.clone(),
                },
            );
            match result {
                Ok(info) => FileCheck {
                    path: source.path.display().to_string(),
                    page_count: info.page_count,
                    error: None,
                },
                Err(error) => FileCheck {
                    path: source.path.display().to_string(),
                    page_count: 0,
                    error: Some(error.to_dto()),
                },
            }
        })
        .collect()
}

pub fn merge(
    registry: &EngineRegistry,
    context: Option<&JobContext>,
    sources: &[SourceSpec],
    destination: &Path,
    policy: OverwritePolicy,
) -> Result<MergeOutcome> {
    if sources.len() < 2 {
        return Err(AppError::InvalidInput(
            "choose at least two PDF files to merge".into(),
        ));
    }
    let total_steps = sources.len() as u64 + 2;
    let mut pages = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        if let Some(context) = context {
            context.check_cancelled()?;
            context.progress(index as u64, total_steps, "Checking files");
        }
        let info = registry
            .inspect(
                &source.path,
                &InspectOptions {
                    password: source.password.clone(),
                },
            )
            .map_err(|error| prefix(&source.path, error))?;
        pages.extend((0..info.page_count).map(|page| PageSpec {
            source: index,
            page,
            extra_rotation: 0,
        }));
    }
    let request = AssembleRequest {
        sources: sources.to_vec(),
        pages,
    };
    let source_paths: Vec<&Path> = sources.iter().map(|s| s.path.as_path()).collect();
    let mut output = SafeOutput::begin(&source_paths, destination, policy)?;
    if let Some(context) = context {
        context.check_cancelled()?;
        context.progress(sources.len() as u64, total_steps, "Merging pages");
    }
    registry.run_with_fallback(Operation::Merge, |backend| {
        backend.assemble(&request, output.file_mut())
    })?;
    if let Some(context) = context {
        context.check_cancelled()?;
        context.progress(sources.len() as u64 + 1, total_steps, "Verifying");
    }
    let page_total = request.pages.len();
    let path: PathBuf = output.commit(pdf_verifier(registry, Some(page_total)))?;
    Ok(MergeOutcome {
        path: path.display().to_string(),
        pages: page_total,
        files: sources.len(),
    })
}

fn prefix(path: &Path, error: AppError) -> AppError {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match error {
        AppError::InvalidPdf(message) => AppError::InvalidPdf(format!("{name}: {message}")),
        AppError::PasswordRequired => AppError::InvalidInput(format!("{name} needs a password")),
        AppError::IncorrectPassword => {
            AppError::InvalidInput(format!("the password for {name} is incorrect"))
        }
        other => other,
    }
}
