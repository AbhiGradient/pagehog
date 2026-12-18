use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;

use crate::error::{AppError, Result};

pub struct LogGuard {
    _worker: WorkerGuard,
}

pub fn init_logging(log_dir: &Path) -> Result<LogGuard> {
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("pagehog")
        .filename_suffix("log")
        .max_log_files(14)
        .build(log_dir)
        .map_err(|error| AppError::Internal(format!("cannot create log file: {error}")))?;
    let (writer, worker) = tracing_appender::non_blocking(appender);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .with_env_filter(filter)
        .try_init();
    Ok(LogGuard { _worker: worker })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_log_file_in_the_log_directory() {
        let dir = tempfile::tempdir().unwrap();
        let guard = init_logging(dir.path()).unwrap();
        tracing::info!("logging smoke test");
        drop(guard);
        let created = std::fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(created, 1);
    }
}
