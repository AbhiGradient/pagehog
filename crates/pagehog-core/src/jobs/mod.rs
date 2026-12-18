use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde_json::Value;
use tokio::runtime::{Builder, Runtime};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::error::{AppError, ErrorDto, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct JobId(Uuid);

impl std::fmt::Display for JobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for JobId {
    type Err = AppError;

    fn from_str(value: &str) -> Result<Self> {
        Uuid::parse_str(value)
            .map(Self)
            .map_err(|_| AppError::InvalidInput("invalid job id".into()))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum JobEvent {
    Started {
        id: JobId,
        kind: String,
    },
    Progress {
        id: JobId,
        done: u64,
        total: u64,
        message: String,
    },
    Finished {
        id: JobId,
        output: Value,
    },
    Failed {
        id: JobId,
        error: ErrorDto,
    },
    Cancelled {
        id: JobId,
    },
}

pub trait EventSink: Send + Sync + 'static {
    fn emit(&self, event: JobEvent);
}

#[derive(Clone)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    fn new() -> Self {
        Self(Arc::new(AtomicBool::new(false)))
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

pub struct JobContext {
    id: JobId,
    token: CancelToken,
    sink: Arc<dyn EventSink>,
}

impl JobContext {
    pub fn id(&self) -> JobId {
        self.id
    }

    pub fn progress(&self, done: u64, total: u64, message: impl Into<String>) {
        self.sink.emit(JobEvent::Progress {
            id: self.id,
            done,
            total,
            message: message.into(),
        });
    }

    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }

    pub fn check_cancelled(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(AppError::Cancelled)
        } else {
            Ok(())
        }
    }
}

pub struct JobManager {
    runtime: Option<Runtime>,
    sink: Arc<dyn EventSink>,
    permits: Arc<Semaphore>,
    tokens: Arc<Mutex<HashMap<JobId, CancelToken>>>,
}

impl JobManager {
    pub fn new(max_concurrent: usize, sink: Arc<dyn EventSink>) -> Result<Self> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("pagehog-jobs")
            .build()?;
        Ok(Self {
            runtime: Some(runtime),
            sink,
            permits: Arc::new(Semaphore::new(max_concurrent.max(1))),
            tokens: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub fn submit<F>(&self, kind: &str, work: F) -> JobId
    where
        F: FnOnce(&JobContext) -> Result<Value> + Send + 'static,
    {
        let id = JobId(Uuid::new_v4());
        let token = CancelToken::new();
        self.tokens
            .lock()
            .expect("job registry lock")
            .insert(id, token.clone());
        let sink = Arc::clone(&self.sink);
        let permits = Arc::clone(&self.permits);
        let tokens = Arc::clone(&self.tokens);
        let kind = kind.to_string();
        let runtime = self.runtime.as_ref().expect("runtime available");
        runtime.spawn(async move {
            let permit = permits.acquire_owned().await;
            if token.is_cancelled() || permit.is_err() {
                sink.emit(JobEvent::Cancelled { id });
                tokens.lock().expect("job registry lock").remove(&id);
                return;
            }
            sink.emit(JobEvent::Started { id, kind });
            let context = JobContext {
                id,
                token: token.clone(),
                sink: Arc::clone(&sink),
            };
            let joined = tokio::task::spawn_blocking(move || work(&context)).await;
            let event = match joined {
                Ok(Ok(output)) => JobEvent::Finished { id, output },
                Ok(Err(AppError::Cancelled)) => JobEvent::Cancelled { id },
                Ok(Err(error)) => JobEvent::Failed {
                    id,
                    error: error.to_dto(),
                },
                Err(_) => JobEvent::Failed {
                    id,
                    error: AppError::Internal("the job stopped unexpectedly".into()).to_dto(),
                },
            };
            tokens.lock().expect("job registry lock").remove(&id);
            sink.emit(event);
            drop(permit);
        });
        id
    }

    pub fn cancel(&self, id: JobId) -> bool {
        match self.tokens.lock().expect("job registry lock").get(&id) {
            Some(token) => {
                token.cancel();
                true
            }
            None => false,
        }
    }

    pub fn active_count(&self) -> usize {
        self.tokens.lock().expect("job registry lock").len()
    }
}

impl Drop for JobManager {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    struct ChannelSink(Mutex<Sender<JobEvent>>);

    impl EventSink for ChannelSink {
        fn emit(&self, event: JobEvent) {
            let _ = self.0.lock().unwrap().send(event);
        }
    }

    fn manager(limit: usize) -> (JobManager, Receiver<JobEvent>) {
        let (tx, rx) = channel();
        (
            JobManager::new(limit, Arc::new(ChannelSink(Mutex::new(tx)))).unwrap(),
            rx,
        )
    }

    fn next(rx: &Receiver<JobEvent>) -> JobEvent {
        rx.recv_timeout(Duration::from_secs(10)).expect("job event")
    }

    #[test]
    fn successful_job_reports_start_progress_and_finish() {
        let (jobs, rx) = manager(2);
        let id = jobs.submit("demo", |ctx| {
            ctx.progress(1, 2, "half");
            Ok(json!({"ok": true}))
        });
        assert!(matches!(next(&rx), JobEvent::Started { id: got, .. } if got == id));
        assert!(matches!(
            next(&rx),
            JobEvent::Progress {
                done: 1,
                total: 2,
                ..
            }
        ));
        match next(&rx) {
            JobEvent::Finished { output, .. } => assert_eq!(output, json!({"ok": true})),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn failing_job_reports_error_code() {
        let (jobs, rx) = manager(1);
        jobs.submit("demo", |_| Err(AppError::InvalidInput("bad".into())));
        let _ = next(&rx);
        match next(&rx) {
            JobEvent::Failed { error, .. } => assert_eq!(error.code, "invalid_input"),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn panicking_job_is_reported_as_failure_not_a_crash() {
        let (jobs, rx) = manager(1);
        jobs.submit("demo", |_| panic!("worker panic"));
        let _ = next(&rx);
        assert!(matches!(next(&rx), JobEvent::Failed { .. }));
    }

    #[test]
    fn running_job_observes_cancellation() {
        let (jobs, rx) = manager(1);
        let id = jobs.submit("demo", |ctx| {
            loop {
                ctx.check_cancelled()?;
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        assert!(matches!(next(&rx), JobEvent::Started { .. }));
        assert!(jobs.cancel(id));
        assert!(matches!(next(&rx), JobEvent::Cancelled { .. }));
    }

    #[test]
    fn concurrency_limit_serialises_jobs() {
        let (jobs, rx) = manager(1);
        let running = Arc::new(AtomicBool::new(false));
        for _ in 0..3 {
            let running = Arc::clone(&running);
            jobs.submit("demo", move |_| {
                assert!(!running.swap(true, Ordering::SeqCst), "two jobs overlapped");
                std::thread::sleep(Duration::from_millis(30));
                running.store(false, Ordering::SeqCst);
                Ok(Value::Null)
            });
        }
        let mut finished = 0;
        while finished < 3 {
            match next(&rx) {
                JobEvent::Finished { .. } => finished += 1,
                JobEvent::Failed { error, .. } => panic!("{}", error.message),
                _ => {}
            }
        }
    }
}
