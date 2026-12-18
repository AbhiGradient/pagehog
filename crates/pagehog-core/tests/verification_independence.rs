mod common;

use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use pagehog_core::AppError;
use pagehog_core::engine::{
    Capabilities, DocumentInfo, EngineRegistry, InspectOptions, Operation, PdfBackend, Support,
};
use pagehog_core::safe_output::{OverwritePolicy, SafeOutput, pdf_verifier};

struct Scripted {
    id: &'static str,
    pages: Result<usize, &'static str>,
}

impl PdfBackend for Scripted {
    fn id(&self) -> &'static str {
        self.id
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities::new().with(Operation::Inspect, Support::Full)
    }
    fn inspect(&self, _: &Path, _: &InspectOptions) -> Result<DocumentInfo, AppError> {
        match self.pages {
            Ok(page_count) => Ok(DocumentInfo {
                backend: self.id.into(),
                page_count,
                encrypted: false,
                repaired: false,
                pdf_version: "1.7".into(),
                pages: Vec::new(),
            }),
            Err(message) => Err(AppError::InvalidPdf(message.into())),
        }
    }
}

fn verify_with(backends: Vec<Scripted>) -> (Result<std::path::PathBuf, AppError>, bool) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("s.pdf");
    std::fs::write(&source, b"x").unwrap();
    let destination = dir.path().join("out.pdf");
    let mut registry = EngineRegistry::new();
    for backend in backends {
        registry = registry.with_backend(Arc::new(backend));
    }
    let mut output = SafeOutput::begin(&[&source], &destination, OverwritePolicy::Refuse).unwrap();
    output.file_mut().write_all(b"%PDF-1.7").unwrap();
    let result = output.commit(pdf_verifier(&registry, Some(3)));
    (result, destination.exists())
}

#[test]
fn output_is_accepted_only_when_every_engine_agrees() {
    let (result, exists) = verify_with(vec![
        Scripted {
            id: "writer",
            pages: Ok(3),
        },
        Scripted {
            id: "independent",
            pages: Ok(3),
        },
    ]);
    assert!(result.is_ok());
    assert!(exists);
}

#[test]
fn an_independent_engine_rejecting_the_output_blocks_it_even_if_the_writer_accepts_it() {
    let (result, exists) = verify_with(vec![
        Scripted {
            id: "writer",
            pages: Ok(3),
        },
        Scripted {
            id: "independent",
            pages: Err("Data format error"),
        },
    ]);
    assert!(matches!(result, Err(AppError::VerificationFailed(m)) if m.contains("independent")));
    assert!(!exists);
}

#[test]
fn engines_that_disagree_on_page_count_block_the_output() {
    let (result, exists) = verify_with(vec![
        Scripted {
            id: "writer",
            pages: Ok(3),
        },
        Scripted {
            id: "independent",
            pages: Ok(2),
        },
    ]);
    assert!(matches!(result, Err(AppError::VerificationFailed(m)) if m.contains("counts")));
    assert!(!exists);
}

#[test]
fn verification_without_any_engine_fails_closed() {
    let (result, exists) = verify_with(Vec::new());
    assert!(matches!(result, Err(AppError::VerificationFailed(_))));
    assert!(!exists);
}
