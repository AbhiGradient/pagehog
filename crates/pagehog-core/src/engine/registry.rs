use std::sync::Arc;

use serde::Serialize;

use super::PdfBackend;
use super::capabilities::{Capabilities, Operation, Support};
use super::info::{DocumentInfo, InspectOptions};
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Serialize)]
pub struct BackendDescription {
    pub id: String,
    pub capabilities: Capabilities,
}

#[derive(Default)]
pub struct EngineRegistry {
    backends: Vec<Arc<dyn PdfBackend>>,
}

impl EngineRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_backend(mut self, backend: Arc<dyn PdfBackend>) -> Self {
        self.backends.push(backend);
        self
    }

    pub fn candidates(&self, operation: Operation) -> Vec<Arc<dyn PdfBackend>> {
        let mut full = Vec::new();
        let mut partial = Vec::new();
        for backend in &self.backends {
            match backend.capabilities().get(operation) {
                Support::Full => full.push(Arc::clone(backend)),
                Support::Partial => partial.push(Arc::clone(backend)),
                Support::None => {}
            }
        }
        full.extend(partial);
        full
    }

    pub fn run_with_fallback<T>(
        &self,
        operation: Operation,
        mut attempt: impl FnMut(&dyn PdfBackend) -> Result<T>,
    ) -> Result<T> {
        let candidates = self.candidates(operation);
        if candidates.is_empty() {
            return Err(AppError::Unsupported(format!(
                "no engine supports {operation:?}"
            )));
        }
        let mut first_error = None;
        for backend in candidates {
            match attempt(backend.as_ref()) {
                Ok(value) => return Ok(value),
                Err(error) if is_backend_independent(&error) => return Err(error),
                Err(error) => {
                    tracing::warn!(backend = backend.id(), ?operation, %error, "engine attempt failed");
                    first_error.get_or_insert(error);
                }
            }
        }
        Err(first_error.unwrap_or_else(|| AppError::Internal("no engine attempted".into())))
    }

    pub fn inspect(
        &self,
        path: &std::path::Path,
        options: &InspectOptions,
    ) -> Result<DocumentInfo> {
        self.run_with_fallback(Operation::Inspect, |backend| backend.inspect(path, options))
    }

    pub fn inspect_everywhere(
        &self,
        path: &std::path::Path,
        options: &InspectOptions,
    ) -> Vec<(&'static str, Result<DocumentInfo>)> {
        self.backends
            .iter()
            .filter(|backend| backend.capabilities().supports(Operation::Inspect))
            .map(|backend| (backend.id(), backend.inspect(path, options)))
            .collect()
    }

    pub fn describe(&self) -> Vec<BackendDescription> {
        self.backends
            .iter()
            .map(|backend| BackendDescription {
                id: backend.id().to_string(),
                capabilities: backend.capabilities(),
            })
            .collect()
    }
}

fn is_backend_independent(error: &AppError) -> bool {
    matches!(
        error,
        AppError::PasswordRequired
            | AppError::IncorrectPassword
            | AppError::Io(_)
            | AppError::Cancelled
            | AppError::InvalidInput(_)
    )
}
