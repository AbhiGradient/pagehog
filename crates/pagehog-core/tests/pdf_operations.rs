mod common;

use common::{crop, fixture, full_registry, mean_abs_diff, render, render_with, sha256_hex};
use pagehog_core::AppError;
use pagehog_core::engine::{InspectOptions, SourceSpec};
use pagehog_core::modules::document::{self, SaveRequest};
use pagehog_core::modules::merger;
use pagehog_core::modules::nup::{
    self, NUpConfig, Orientation, PageOrder, PaperSize, ReadingDirection, SlotOrder,
};
use pagehog_core::safe_output::OverwritePolicy;
use pagehog_core::session::DocumentModel;

fn spec(name: &str) -> SourceSpec {
    SourceSpec::new(fixture(name))
}

fn pages_of(path: &std::path::Path) -> usize {
    full_registry()
        .inspect(path, &InspectOptions::default())
        .expect("output opens")
        .page_count
}

#[test]
fn merge_keeps_every_page_visually_identical_and_sources_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("merged.pdf");
    let names = [
        "plain_a4_3pages.pdf",
        "mixed_sizes.pdf",
        "rotated_pages.pdf",
    ];
    let before: Vec<String> = names.iter().map(|n| sha256_hex(&fixture(n))).collect();
    let sources: Vec<SourceSpec> = names.iter().map(|n| spec(n)).collect();
    let outcome = merger::merge(
        &full_registry(),
        None,
        &sources,
        &out,
        OverwritePolicy::Refuse,
    )
    .unwrap();
    assert_eq!(outcome.pages, 14);
    assert_eq!(pages_of(&out), 14);
    let mut index = 0;
    for name in names {
        let count = pages_of(&fixture(name));
        for page in 0..count {
            let expected = render(&fixture(name), page, 160);
            let actual = render(&out, index, 160);
            assert_eq!(
                (expected.width, expected.height),
                (actual.width, actual.height),
                "{name} p{page}"
            );
            assert!(
                mean_abs_diff(&expected, &actual) < 1.0,
                "{name} p{page} differs"
            );
            index += 1;
        }
    }
    let after: Vec<String> = names.iter().map(|n| sha256_hex(&fixture(n))).collect();
    assert_eq!(before, after);
}

#[test]
fn merge_rejects_corrupt_input_naming_it_and_leaves_no_output() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("merged.pdf");
    let sources = vec![spec("plain_a4_3pages.pdf"), spec("not_a_pdf.pdf")];
    let error = merger::merge(
        &full_registry(),
        None,
        &sources,
        &out,
        OverwritePolicy::Refuse,
    )
    .unwrap_err();
    assert!(error.to_string().contains("not_a_pdf.pdf"), "{error}");
    assert!(!out.exists());
    assert_eq!(common::leftover_temp_files(dir.path()), 0);
}

#[test]
fn merge_refuses_existing_output_and_source_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("merged.pdf");
    std::fs::write(&out, b"keep me").unwrap();
    let sources = vec![spec("plain_a4_3pages.pdf"), spec("linearized.pdf")];
    let error = merger::merge(
        &full_registry(),
        None,
        &sources,
        &out,
        OverwritePolicy::Refuse,
    )
    .unwrap_err();
    assert!(matches!(error, AppError::OutputExists(_)));
    assert_eq!(std::fs::read(&out).unwrap(), b"keep me");
    let copy = dir.path().join("copy.pdf");
    std::fs::copy(fixture("plain_a4_3pages.pdf"), &copy).unwrap();
    let sources = vec![SourceSpec::new(&copy), spec("linearized.pdf")];
    let error = merger::merge(
        &full_registry(),
        None,
        &sources,
        &copy,
        OverwritePolicy::ReplaceExisting,
    )
    .unwrap_err();
    assert!(matches!(error, AppError::SourceOverwriteRefused(_)));
}

#[test]
fn merge_handles_password_protected_input() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("merged.pdf");
    let mut locked = spec("encrypted_aes256.pdf");
    let error = merger::merge(
        &full_registry(),
        None,
        &[spec("plain_a4_3pages.pdf"), locked.clone()],
        &out,
        OverwritePolicy::Refuse,
    )
    .unwrap_err();
    assert!(error.to_string().contains("password"), "{error}");
    locked.password = Some("secret".into());
    let outcome = merger::merge(
        &full_registry(),
        None,
        &[spec("plain_a4_3pages.pdf"), locked],
        &out,
        OverwritePolicy::Refuse,
    )
    .unwrap();
    assert_eq!(outcome.pages, 5);
    assert_eq!(pages_of(&out), 5);
}

#[test]
fn check_files_reports_each_problem_separately() {
    let checks = merger::check_files(
        &full_registry(),
        &[
            spec("plain_a4_3pages.pdf"),
            spec("zero_byte.pdf"),
            spec("encrypted_aes128.pdf"),
        ],
    );
    assert_eq!(checks[0].page_count, 3);
    assert!(checks[0].error.is_none());
    assert!(checks[1].error.is_some());
    assert_eq!(checks[2].error.as_ref().unwrap().code, "password_required");
}

fn model_for(name: &str) -> DocumentModel {
    let info = full_registry()
        .inspect(&fixture(name), &InspectOptions::default())
        .unwrap();
    DocumentModel::from_info(&fixture(name), None, &info)
}

fn save(model: &DocumentModel, only: Option<&[u64]>) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("saved.pdf");
    let tmp = dir.path().join("tmp");
    std::fs::create_dir(&tmp).unwrap();
    document::save_model(
        &full_registry(),
        None,
        model,
        &SaveRequest {
            destination: &out,
            policy: OverwritePolicy::Refuse,
            only_pages: only,
            temp_dir: &tmp,
        },
    )
    .unwrap();
    (dir, out)
}

#[test]
fn organizer_reorder_delete_duplicate_rotate_roundtrip_matches_renders() {
    let source = fixture("mixed_sizes.pdf");
    let mut model = model_for("mixed_sizes.pdf");
    let id = |m: &DocumentModel, i: usize| m.pages[i].id;
    model = document::move_pages(&model, &[id(&model, 6)], 0).unwrap();
    model = document::delete_pages(&model, &[id(&model, 2)]).unwrap();
    model = document::duplicate_pages(&model, &[id(&model, 1)]).unwrap();
    model = document::rotate_pages(&model, &[id(&model, 0)], 90).unwrap();
    let (_dir, out) = save(&model, None);
    assert_eq!(pages_of(&out), model.pages.len());
    for (index, page) in model.pages.iter().enumerate() {
        let expected = common::render_with(&source, None, page.page, page.extra_rotation, 140);
        let actual = render(&out, index, 140);
        assert_eq!(
            (expected.width, expected.height),
            (actual.width, actual.height),
            "out page {index}"
        );
        assert!(mean_abs_diff(&expected, &actual) < 1.0, "out page {index}");
    }
}

#[test]
fn organizer_extract_subset_keeps_document_order() {
    let model = model_for("plain_a4_3pages.pdf");
    let ids = [model.pages[2].id, model.pages[0].id];
    let (_dir, out) = save(&model, Some(&ids));
    assert_eq!(pages_of(&out), 2);
    let first = render(&fixture("plain_a4_3pages.pdf"), 0, 120);
    assert!(mean_abs_diff(&first, &render(&out, 0, 120)) < 1.0);
}

#[test]
fn organizer_inserts_pages_from_another_document() {
    let mut model = model_for("plain_a4_3pages.pdf");
    let other = full_registry()
        .inspect(&fixture("rotated_pages.pdf"), &InspectOptions::default())
        .unwrap();
    let source = model.add_source(fixture("rotated_pages.pdf"), None, other.pages.clone());
    model = document::insert_pages(&model, source, &[1, 3], 1).unwrap();
    let (_dir, out) = save(&model, None);
    assert_eq!(pages_of(&out), 5);
    let expected = render(&fixture("rotated_pages.pdf"), 1, 150);
    assert!(mean_abs_diff(&expected, &render(&out, 1, 150)) < 1.0);
}

#[test]
fn encrypted_source_saves_with_password() {
    let info = full_registry()
        .inspect(
            &fixture("encrypted_aes256.pdf"),
            &InspectOptions {
                password: Some("secret".into()),
            },
        )
        .unwrap();
    let model = DocumentModel::from_info(
        &fixture("encrypted_aes256.pdf"),
        Some("secret".into()),
        &info,
    );
    let (_dir, out) = save(&model, None);
    assert_eq!(pages_of(&out), 2);
    let expected = render_with(&fixture("encrypted_aes256.pdf"), Some("secret"), 0, 0, 120);
    assert!(mean_abs_diff(&expected, &render(&out, 0, 120)) < 1.0);
}

#[test]
fn large_document_reverses_without_losing_pages() {
    let mut model = model_for("large_2000_pages.pdf");
    let ids: Vec<u64> = model.pages.iter().take(1000).map(|p| p.id).collect();
    model = document::move_pages(&model, &ids, 1000).unwrap();
    let started = std::time::Instant::now();
    let (_dir, out) = save(&model, None);
    assert_eq!(pages_of(&out), 2000);
    eprintln!("2000-page save took {:?}", started.elapsed());
}

fn grid(rows: u32, cols: u32, orientation: Orientation) -> NUpConfig {
    NUpConfig {
        rows,
        cols,
        paper: PaperSize::A4,
        orientation,
        margin_top: 18.0,
        margin_right: 18.0,
        margin_bottom: 18.0,
        margin_left: 18.0,
        gutter_x: 12.0,
        gutter_y: 12.0,
        slot_order: SlotOrder::RowMajor,
        direction: ReadingDirection::LeftToRight,
        page_order: PageOrder::Sequential,
        draw_borders: false,
    }
}

fn assert_nup_cells_match(name: &str, config: &NUpConfig) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("nup.pdf");
    let source = spec(name);
    let registry = full_registry();
    let outcome = nup::run(
        &registry,
        None,
        &source,
        config,
        &out,
        OverwritePolicy::Refuse,
    )
    .unwrap();
    let pages = pages_of(&fixture(name));
    let per_sheet = (config.rows * config.cols) as usize;
    assert_eq!(outcome.sheets, pages.div_ceil(per_sheet));
    assert_eq!(pages_of(&out), outcome.sheets);
    let (sheet_w, sheet_h) = config.sheet_size();
    let px_per_pt = 2.0;
    let info = registry
        .inspect(&fixture(name), &InspectOptions::default())
        .unwrap();
    let infos = info.pages;
    let sheets = nup::build_sheets_for_tests(config, pages);
    for (sheet_index, sheet) in sheets.iter().enumerate() {
        let raster = render(&out, sheet_index, (sheet_w * px_per_pt) as u32);
        for placement in &sheet.placements {
            let page = &infos[placement.page];
            let scale = (placement.width / page.width_pt).min(placement.height / page.height_pt);
            let (w, h) = (page.width_pt * scale, page.height_pt * scale);
            let x = placement.x + (placement.width - w) / 2.0;
            let y_top = sheet_h - (placement.y + placement.height) + (placement.height - h) / 2.0;
            let (cx, cy) = (
                (x * px_per_pt).round() as usize,
                (y_top * px_per_pt).round() as usize,
            );
            let (cw, ch) = (
                (w * px_per_pt).round() as usize,
                (h * px_per_pt).round() as usize,
            );
            let reference = render(&fixture(name), placement.page, cw as u32);
            let (cw, ch) = (cw.min(reference.width), ch.min(reference.height));
            assert!(cw > 24 && ch > 24, "cell too small to verify");
            let inner = 6;
            let expected = crop(&reference, inner, inner, cw - 2 * inner, ch - 2 * inner);
            let mut best = (f64::MAX, 0i32, 0i32);
            let mut at_zero = f64::MAX;
            for dy in -4i32..=4 {
                for dx in -4i32..=4 {
                    let actual = crop(
                        &raster,
                        (cx as i32 + inner as i32 + dx) as usize,
                        (cy as i32 + inner as i32 + dy) as usize,
                        cw - 2 * inner,
                        ch - 2 * inner,
                    );
                    let diff = mean_abs_diff(&expected, &actual);
                    if dx == 0 && dy == 0 {
                        at_zero = diff;
                    }
                    if diff < best.0 {
                        best = (diff, dx, dy);
                    }
                }
            }
            assert!(
                (at_zero <= best.0 * 1.1 + 0.5 || (best.1.abs() <= 1 && best.2.abs() <= 1))
                    && best.0 < 14.0,
                "{name} sheet {sheet_index} page {} best {:?} at zero {at_zero}",
                placement.page,
                best
            );
        }
    }
}

#[test]
fn nup_places_pages_where_the_layout_says_for_each_grid() {
    for (rows, cols, orientation) in [
        (1, 2, Orientation::Landscape),
        (2, 2, Orientation::Portrait),
        (3, 2, Orientation::Portrait),
        (2, 4, Orientation::Landscape),
        (3, 3, Orientation::Portrait),
        (4, 4, Orientation::Portrait),
    ] {
        assert_nup_cells_match("plain_a4_3pages.pdf", &grid(rows, cols, orientation));
    }
}

#[test]
fn nup_handles_rotation_mixed_sizes_and_unusual_boxes() {
    assert_nup_cells_match("rotated_pages.pdf", &grid(2, 2, Orientation::Portrait));
    assert_nup_cells_match("mixed_sizes.pdf", &grid(2, 2, Orientation::Portrait));
    assert_nup_cells_match(
        "inherited_rotation.pdf",
        &grid(1, 2, Orientation::Landscape),
    );
    assert_nup_cells_match("inherited_mediabox.pdf", &grid(2, 1, Orientation::Portrait));
}

#[test]
fn nup_preview_renders_the_requested_sheet() {
    let dir = tempfile::tempdir().unwrap();
    let (rendered, total) = nup::preview(
        &full_registry(),
        dir.path(),
        &spec("mixed_sizes.pdf"),
        &grid(2, 2, Orientation::Portrait),
        1,
        300,
    )
    .unwrap();
    assert_eq!(total, 2);
    assert_eq!(rendered.width, 300);
    assert!(rendered.png.starts_with(&[0x89, b'P', b'N', b'G']));
}
