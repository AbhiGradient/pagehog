use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use pagehog_core::engine::{EngineRegistry, LopdfBackend, PdfiumBackend};
use pagehog_core::jobs::{EventSink, JobEvent, JobManager};
use pagehog_core::logging::{LogGuard, init_logging};
use pagehog_core::paths::AppPaths;
use pagehog_core::session::{DocumentModel, SessionManager};
use pagehog_core::storage::Database;
use pagehog_core::{AppError, Result};
use tauri::{AppHandle, Emitter, Manager};

const HISTORY_LIMIT: usize = 200;
const MAX_CONCURRENT_JOBS: usize = 2;

pub struct AppState {
    pub paths: AppPaths,
    pub db: Database,
    pub registry: Arc<EngineRegistry>,
    pub sessions: Mutex<SessionManager<DocumentModel>>,
    pub jobs: JobManager,
    _log: LogGuard,
}

struct TauriSink {
    app: AppHandle,
}

impl EventSink for TauriSink {
    fn emit(&self, event: JobEvent) {
        if let Err(error) = self.app.emit("job:event", &event) {
            tracing::warn!(%error, "could not deliver job event");
        }
    }
}

fn pdfium_directory(app: &AppHandle) -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        let dev = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/resources"));
        if dev.is_dir() {
            return Some(dev);
        }
    }
    app.path().resource_dir().ok()
}

impl AppState {
    pub fn initialize(app: AppHandle) -> Result<Self> {
        let paths = AppPaths::resolve_default()?;
        paths.ensure_created()?;
        paths.clear_temp()?;
        let log = init_logging(&paths.log_dir)?;
        let db = Database::open(&paths.db_path)?;
        let mut registry = EngineRegistry::new().with_backend(Arc::new(LopdfBackend));
        match PdfiumBackend::load(pdfium_directory(&app).as_deref()) {
            Ok(pdfium) => registry = registry.with_backend(Arc::new(pdfium)),
            Err(error) => {
                tracing::error!(%error, "PDFium unavailable: viewing and page tools are disabled")
            }
        }
        let jobs = JobManager::new(MAX_CONCURRENT_JOBS, Arc::new(TauriSink { app }))?;
        tracing::info!(version = pagehog_core::APP_VERSION, "Pagehog started");
        Ok(Self {
            paths,
            db,
            registry: Arc::new(registry),
            sessions: Mutex::new(SessionManager::new(HISTORY_LIMIT)),
            jobs,
            _log: log,
        })
    }

    pub fn lock_sessions(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, SessionManager<DocumentModel>>> {
        self.sessions
            .lock()
            .map_err(|_| AppError::Internal("session lock poisoned".into()))
    }

    pub fn log_operation(&self, kind: &str, result: &Result<serde_json::Value>) {
        let (status, summary) = match result {
            Ok(value) => ("ok", value.to_string()),
            Err(AppError::Cancelled) => ("cancelled", String::new()),
            Err(error) => ("failed", error.to_string()),
        };
        if let Err(error) = self.db.record_operation(kind, status, &summary) {
            tracing::warn!(%error, "could not record operation");
        }
    }
}
