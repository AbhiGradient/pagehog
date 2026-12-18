mod common;

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use pagehog_core::AppError;
use pagehog_core::engine::{EngineRegistry, LopdfBackend};
use pagehog_core::safe_output::{OverwritePolicy, SafeOutput, pdf_verifier, write_verified_pdf};

fn registry() -> EngineRegistry {
    EngineRegistry::new().with_backend(Arc::new(LopdfBackend))
}

struct Workspace {
    dir: tempfile::TempDir,
    source: PathBuf,
}

fn workspace() -> Workspace {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.pdf");
    fs::copy(common::fixture("plain_a4_3pages.pdf"), &source).unwrap();
    Workspace { dir, source }
}

fn copy_source(source: &PathBuf) -> impl FnOnce(&mut fs::File) -> pagehog_core::Result<()> + '_ {
    move |file| {
        file.write_all(&fs::read(source)?)?;
        Ok(())
    }
}

#[test]
fn verified_output_is_created_and_source_is_untouched() {
    let ws = workspace();
    let before = common::sha256_hex(&ws.source);
    let destination = ws.dir.path().join("out.pdf");
    let written = write_verified_pdf(
        &registry(),
        &[&ws.source],
        &destination,
        OverwritePolicy::Refuse,
        Some(3),
        copy_source(&ws.source),
    )
    .unwrap();
    assert_eq!(written, destination);
    assert_eq!(common::sha256_hex(&ws.source), before);
    assert_eq!(common::sha256_hex(&destination), before);
    assert_eq!(common::leftover_temp_files(ws.dir.path()), 0);
}

#[test]
fn writing_over_a_source_is_refused_even_when_replacement_is_allowed() {
    let ws = workspace();
    let before = common::sha256_hex(&ws.source);
    let error = SafeOutput::begin(&[&ws.source], &ws.source, OverwritePolicy::ReplaceExisting)
        .err()
        .expect("must refuse");
    assert!(matches!(error, AppError::SourceOverwriteRefused(_)));
    assert_eq!(common::sha256_hex(&ws.source), before);
    assert_eq!(common::leftover_temp_files(ws.dir.path()), 0);
}

#[test]
fn any_source_in_a_multi_source_operation_is_protected() {
    let ws = workspace();
    let second = ws.dir.path().join("second.pdf");
    fs::copy(common::fixture("mixed_sizes.pdf"), &second).unwrap();
    let error = SafeOutput::begin(
        &[&ws.source, &second],
        &second,
        OverwritePolicy::ReplaceExisting,
    )
    .err()
    .expect("must refuse");
    assert!(matches!(error, AppError::SourceOverwriteRefused(_)));
}

#[cfg(unix)]
#[test]
fn a_hard_link_to_a_source_is_recognised_as_the_source() {
    let ws = workspace();
    let link = ws.dir.path().join("alias.pdf");
    fs::hard_link(&ws.source, &link).unwrap();
    let error = SafeOutput::begin(&[&ws.source], &link, OverwritePolicy::ReplaceExisting)
        .err()
        .expect("must refuse");
    assert!(matches!(error, AppError::SourceOverwriteRefused(_)));
}

#[test]
fn existing_unrelated_file_is_protected_by_the_default_policy() {
    let ws = workspace();
    let existing = ws.dir.path().join("existing.pdf");
    fs::write(&existing, b"keep me").unwrap();
    let error = SafeOutput::begin(&[&ws.source], &existing, OverwritePolicy::Refuse)
        .err()
        .expect("must refuse");
    assert!(matches!(error, AppError::OutputExists(_)));
    assert_eq!(fs::read(&existing).unwrap(), b"keep me");
}

#[test]
fn explicit_replacement_of_an_unrelated_file_succeeds_atomically() {
    let ws = workspace();
    let existing = ws.dir.path().join("existing.pdf");
    fs::write(&existing, b"old").unwrap();
    write_verified_pdf(
        &registry(),
        &[&ws.source],
        &existing,
        OverwritePolicy::ReplaceExisting,
        Some(3),
        copy_source(&ws.source),
    )
    .unwrap();
    assert_eq!(
        common::sha256_hex(&existing),
        common::sha256_hex(&ws.source)
    );
}

#[test]
fn a_destination_created_during_the_write_is_not_clobbered() {
    let ws = workspace();
    let destination = ws.dir.path().join("race.pdf");
    let mut output =
        SafeOutput::begin(&[&ws.source], &destination, OverwritePolicy::Refuse).unwrap();
    output
        .file_mut()
        .write_all(&fs::read(&ws.source).unwrap())
        .unwrap();
    fs::write(&destination, b"someone else").unwrap();
    let error = output
        .commit(pdf_verifier(&registry(), Some(3)))
        .unwrap_err();
    assert!(matches!(error, AppError::OutputExists(_)));
    assert_eq!(fs::read(&destination).unwrap(), b"someone else");
    assert_eq!(common::leftover_temp_files(ws.dir.path()), 0);
}

#[test]
fn output_that_fails_verification_is_discarded() {
    let ws = workspace();
    let destination = ws.dir.path().join("bad.pdf");
    let error = write_verified_pdf(
        &registry(),
        &[&ws.source],
        &destination,
        OverwritePolicy::Refuse,
        None,
        |file| {
            file.write_all(b"this is not a pdf")?;
            Ok(())
        },
    )
    .unwrap_err();
    assert!(matches!(error, AppError::VerificationFailed(_)));
    assert!(!destination.exists());
    assert_eq!(common::leftover_temp_files(ws.dir.path()), 0);
}

#[test]
fn page_count_mismatch_fails_verification() {
    let ws = workspace();
    let destination = ws.dir.path().join("wrong.pdf");
    let error = write_verified_pdf(
        &registry(),
        &[&ws.source],
        &destination,
        OverwritePolicy::Refuse,
        Some(5),
        copy_source(&ws.source),
    )
    .unwrap_err();
    assert!(
        matches!(error, AppError::VerificationFailed(message) if message.contains("expected 5"))
    );
    assert!(!destination.exists());
}

#[test]
fn a_failing_writer_leaves_no_partial_output() {
    let ws = workspace();
    let destination = ws.dir.path().join("partial.pdf");
    let error = write_verified_pdf(
        &registry(),
        &[&ws.source],
        &destination,
        OverwritePolicy::Refuse,
        None,
        |file| {
            file.write_all(b"%PDF-1.7 partial")?;
            Err(AppError::Internal("disk exploded".into()))
        },
    )
    .unwrap_err();
    assert!(matches!(error, AppError::Internal(_)));
    assert!(!destination.exists());
    assert_eq!(common::leftover_temp_files(ws.dir.path()), 0);
}

#[test]
fn missing_destination_folder_is_rejected_before_anything_is_written() {
    let ws = workspace();
    let destination = ws.dir.path().join("no-such-folder").join("out.pdf");
    let error = SafeOutput::begin(&[&ws.source], &destination, OverwritePolicy::Refuse)
        .err()
        .expect("must refuse");
    assert!(matches!(error, AppError::InvalidInput(_)));
}

#[test]
fn a_folder_is_not_accepted_as_a_destination_file() {
    let ws = workspace();
    let error = SafeOutput::begin(&[&ws.source], ws.dir.path(), OverwritePolicy::Refuse)
        .err()
        .expect("must refuse");
    assert!(matches!(error, AppError::InvalidInput(_)));
}

#[cfg(unix)]
#[test]
fn read_only_destination_folder_is_reported_as_an_io_error() {
    use std::os::unix::fs::PermissionsExt;
    let ws = workspace();
    let locked = ws.dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let probe = locked.join("probe");
    if fs::write(&probe, b"x").is_ok() {
        eprintln!("skipped: running with privileges that bypass directory permissions");
        let _ = fs::remove_file(&probe);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let error = SafeOutput::begin(
        &[&ws.source],
        &locked.join("out.pdf"),
        OverwritePolicy::Refuse,
    )
    .err()
    .expect("must fail");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(error, AppError::Io(_)));
}
