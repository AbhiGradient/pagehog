mod common;

use std::sync::Arc;

use pagehog_core::AppError;
use pagehog_core::engine::{EngineRegistry, InspectOptions, LopdfBackend};
use serde_json::Value;

fn registry() -> EngineRegistry {
    EngineRegistry::new().with_backend(Arc::new(LopdfBackend))
}

fn opts(password: Option<&str>) -> InspectOptions {
    InspectOptions {
        password: password.map(str::to_string),
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.5
}

fn assert_pages_match(entry: &Value, info: &pagehog_core::engine::DocumentInfo) {
    let name = entry["file"].as_str().unwrap();
    assert_eq!(
        info.page_count as u64,
        entry["page_count"].as_u64().unwrap(),
        "{name} page count"
    );
    let expected: Vec<&Value> = entry["pages"].as_array().unwrap().iter().collect();
    if expected.is_empty() && entry.get("uniform_page").is_some() {
        let uniform = &entry["uniform_page"];
        for page in [info.pages.first().unwrap(), info.pages.last().unwrap()] {
            assert!(
                close(page.width_pt, uniform["width"].as_f64().unwrap()),
                "{name} width"
            );
            assert!(
                close(page.height_pt, uniform["height"].as_f64().unwrap()),
                "{name} height"
            );
        }
        return;
    }
    assert_eq!(info.pages.len(), expected.len(), "{name}");
    for (page, want) in info.pages.iter().zip(expected) {
        assert!(
            close(page.width_pt, want["width"].as_f64().unwrap()),
            "{name} p{} width {} vs {}",
            page.index,
            page.width_pt,
            want["width"]
        );
        assert!(
            close(page.height_pt, want["height"].as_f64().unwrap()),
            "{name} p{} height",
            page.index
        );
        assert_eq!(
            page.rotation as u64,
            want["rotation"].as_u64().unwrap(),
            "{name} p{} rotation",
            page.index
        );
    }
}

#[test]
fn every_fixture_behaves_as_the_manifest_declares() {
    let registry = registry();
    let mut checked = 0;
    for entry in common::manifest() {
        let name = entry["file"].as_str().unwrap().to_string();
        let path = common::fixture(&name);
        let status = entry["status"].as_str().unwrap();
        match status {
            "ok" | "ok_restricted" | "zero_pages" => {
                let info = registry
                    .inspect(&path, &opts(None))
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_pages_match(&entry, &info);
                assert!(!info.repaired, "{name} should not need repair");
            }
            "needs_password" => {
                let password = entry["password"].as_str().unwrap();
                assert!(
                    matches!(
                        registry.inspect(&path, &opts(None)),
                        Err(AppError::PasswordRequired)
                    ),
                    "{name} without password"
                );
                assert!(
                    matches!(
                        registry.inspect(&path, &opts(Some("wrong"))),
                        Err(AppError::IncorrectPassword)
                    ),
                    "{name} wrong password"
                );
                let info = registry
                    .inspect(&path, &opts(Some(password)))
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
                assert!(info.encrypted);
                assert_pages_match(&entry, &info);
            }
            "malformed" => {
                let error = registry.inspect(&path, &opts(None)).expect_err(&name);
                assert_eq!(error.code(), "invalid_pdf", "{name}");
            }
            "malformed_or_repaired" => match registry.inspect(&path, &opts(None)) {
                Ok(info) => assert!(
                    info.repaired,
                    "{name} accepted without being flagged as repaired"
                ),
                Err(error) => assert_eq!(error.code(), "invalid_pdf", "{name}"),
            },
            other => panic!("unknown status {other} for {name}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 23);
}

#[test]
fn rotation_and_inheritance_are_resolved_per_page() {
    let registry = registry();
    let rotated = registry
        .inspect(&common::fixture("rotated_pages.pdf"), &opts(None))
        .unwrap();
    let rotations: Vec<u16> = rotated.pages.iter().map(|p| p.rotation).collect();
    assert_eq!(rotations, [0, 90, 180, 270]);
    assert!(close(rotated.pages[1].width_pt, 841.89) && close(rotated.pages[1].height_pt, 595.28));
    let inherited = registry
        .inspect(&common::fixture("inherited_rotation.pdf"), &opts(None))
        .unwrap();
    assert!(inherited.pages.iter().all(|p| p.rotation == 90));
}

#[test]
fn crop_box_media_box_origin_and_extreme_sizes_are_handled() {
    let registry = registry();
    let info = registry
        .inspect(&common::fixture("unusual_boxes.pdf"), &opts(None))
        .unwrap();
    assert!(close(info.pages[0].width_pt, 400.0) && close(info.pages[0].height_pt, 500.0));
    assert_eq!(info.pages[0].media_box, [100.0, 100.0, 500.0, 600.0]);
    assert!(close(info.pages[1].width_pt, 200.0) && close(info.pages[1].height_pt, 300.0));
    assert!(info.pages[1].crop_box.is_some());
    assert!(close(info.pages[2].width_pt, 14400.0));
    let reversed = registry
        .inspect(&common::fixture("reversed_mediabox.pdf"), &opts(None))
        .unwrap();
    assert_eq!(reversed.pages[0].media_box, [0.0, 0.0, 500.0, 600.0]);
}

#[test]
fn repaired_documents_are_flagged_so_the_ui_can_warn() {
    let registry = registry();
    let info = registry
        .inspect(&common::fixture("bad_startxref.pdf"), &opts(None))
        .unwrap();
    assert!(info.repaired);
    assert_eq!(info.page_count, 3);
}

#[test]
fn encrypted_documents_without_a_password_never_look_like_empty_documents() {
    let registry = registry();
    for name in [
        "encrypted_rc4_128.pdf",
        "encrypted_aes128.pdf",
        "encrypted_aes256.pdf",
    ] {
        let result = registry.inspect(&common::fixture(name), &opts(None));
        assert!(matches!(result, Err(AppError::PasswordRequired)), "{name}");
    }
}

#[test]
fn owner_restricted_documents_open_with_the_empty_user_password() {
    let info = registry()
        .inspect(&common::fixture("owner_restricted.pdf"), &opts(None))
        .unwrap();
    assert!(info.encrypted);
    assert_eq!(info.page_count, 2);
}

#[test]
fn large_document_is_inspected_within_a_generous_time_budget() {
    let started = std::time::Instant::now();
    let info = registry()
        .inspect(&common::fixture("large_2000_pages.pdf"), &opts(None))
        .unwrap();
    assert_eq!(info.page_count, 2000);
    assert!(started.elapsed().as_secs() < 30);
}

#[test]
fn missing_file_is_an_io_error_not_an_invalid_pdf() {
    let error = registry()
        .inspect(std::path::Path::new("definitely-missing.pdf"), &opts(None))
        .unwrap_err();
    assert_eq!(error.code(), "io");
}
