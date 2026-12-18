use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use pagehog_core::AppError;
use pagehog_core::engine::{
    Capabilities, DocumentInfo, EngineRegistry, InspectOptions, Operation, PdfBackend, Support,
};

struct Scripted {
    id: &'static str,
    support: Support,
    outcome: fn() -> Result<DocumentInfo, AppError>,
    calls: Arc<AtomicUsize>,
}

impl PdfBackend for Scripted {
    fn id(&self) -> &'static str {
        self.id
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities::new().with(Operation::Inspect, self.support)
    }
    fn inspect(&self, _: &Path, _: &InspectOptions) -> Result<DocumentInfo, AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        (self.outcome)()
    }
}

fn info(backend: &str) -> DocumentInfo {
    DocumentInfo {
        backend: backend.into(),
        page_count: 1,
        encrypted: false,
        repaired: false,
        pdf_version: "1.7".into(),
        pages: Vec::new(),
    }
}

fn scripted(
    id: &'static str,
    support: Support,
    outcome: fn() -> Result<DocumentInfo, AppError>,
) -> (Arc<Scripted>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    (
        Arc::new(Scripted {
            id,
            support,
            outcome,
            calls: Arc::clone(&calls),
        }),
        calls,
    )
}

fn run(registry: &EngineRegistry) -> Result<DocumentInfo, AppError> {
    registry.inspect(Path::new("x.pdf"), &InspectOptions::default())
}

#[test]
fn parse_failure_falls_through_to_the_next_backend() {
    let (broken, broken_calls) = scripted("broken", Support::Full, || {
        Err(AppError::InvalidPdf("bad".into()))
    });
    let (good, _) = scripted("good", Support::Full, || Ok(info("good")));
    let registry = EngineRegistry::new()
        .with_backend(broken)
        .with_backend(good);
    assert_eq!(run(&registry).unwrap().backend, "good");
    assert_eq!(broken_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn password_errors_do_not_fall_through() {
    let (locked, _) = scripted("locked", Support::Full, || Err(AppError::PasswordRequired));
    let (good, good_calls) = scripted("good", Support::Full, || Ok(info("good")));
    let registry = EngineRegistry::new()
        .with_backend(locked)
        .with_backend(good);
    assert!(matches!(run(&registry), Err(AppError::PasswordRequired)));
    assert_eq!(good_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn full_support_is_preferred_over_partial_regardless_of_registration_order() {
    let (partial, partial_calls) = scripted("partial", Support::Partial, || Ok(info("partial")));
    let (full, _) = scripted("full", Support::Full, || Ok(info("full")));
    let registry = EngineRegistry::new()
        .with_backend(partial)
        .with_backend(full);
    assert_eq!(run(&registry).unwrap().backend, "full");
    assert_eq!(partial_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn backend_without_the_capability_is_never_called() {
    let (none, none_calls) = scripted("none", Support::None, || Ok(info("none")));
    let registry = EngineRegistry::new().with_backend(none);
    assert!(matches!(run(&registry), Err(AppError::Unsupported(_))));
    assert_eq!(none_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn when_every_backend_fails_the_first_error_is_reported() {
    let (a, _) = scripted("a", Support::Full, || {
        Err(AppError::InvalidPdf("first".into()))
    });
    let (b, _) = scripted("b", Support::Full, || {
        Err(AppError::InvalidPdf("second".into()))
    });
    let registry = EngineRegistry::new().with_backend(a).with_backend(b);
    match run(&registry) {
        Err(AppError::InvalidPdf(message)) => assert_eq!(message, "first"),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn describe_lists_registered_backends_and_capabilities() {
    let (a, _) = scripted("a", Support::Full, || Ok(info("a")));
    let described = EngineRegistry::new().with_backend(a).describe();
    assert_eq!(described.len(), 1);
    assert!(described[0].capabilities.supports(Operation::Inspect));
    assert!(!described[0].capabilities.supports(Operation::Merge));
}
