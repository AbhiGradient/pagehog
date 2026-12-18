mod common;

use std::fs::File;

use common::{Raster, changed_pixels, fixture, full_registry, pdfium, render};
use pagehog_core::engine::{InspectOptions, LopdfBackend, PdfBackend, SearchRequest, SourceSpec};
use pagehog_core::model::{Annotation, AnnotationColor, AnnotationKind};
use pagehog_core::modules::document::{self, SaveRequest};
use pagehog_core::safe_output::OverwritePolicy;
use pagehog_core::session::DocumentModel;

fn annotation(page: u64, kind: AnnotationKind, width: f64, opacity: f64) -> Annotation {
    Annotation {
        id: 7,
        page,
        kind,
        color: AnnotationColor::Black,
        width,
        opacity,
    }
}

fn write(source: &str, annotations: &[Annotation]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("annotated.pdf");
    let mut file = File::create(&out).unwrap();
    LopdfBackend
        .write_annotations(&fixture(source), annotations, &mut file)
        .unwrap();
    (dir, out)
}

fn region(raster: &Raster, rect: [f64; 4], pad: f64) -> [usize; 4] {
    let (w, h) = (raster.width as f64, raster.height as f64);
    [
        ((rect[0] - pad) * w).max(0.0) as usize,
        ((rect[1] - pad) * h).max(0.0) as usize,
        ((rect[0] + rect[2] + pad) * w).ceil() as usize,
        ((rect[1] + rect[3] + pad) * h).ceil() as usize,
    ]
}

#[test]
fn highlight_lands_exactly_on_the_display_rectangle_for_every_rotation() {
    let rect = [0.25, 0.30, 0.5, 0.2];
    for page in 0..4 {
        let (_dir, out) = write(
            "rotated_pages.pdf",
            &[annotation(
                page,
                AnnotationKind::Highlight { rect },
                1.0,
                0.5,
            )],
        );
        let before = render(&fixture("rotated_pages.pdf"), page as usize, 400);
        let after = render(&out, page as usize, 400);
        let inside = region(&before, rect, -0.01);
        let area = (inside[2] - inside[0]) * (inside[3] - inside[1]);
        let changed_inside = changed_pixels(&before, &after, Some(inside));
        assert!(
            changed_inside * 100 >= area * 60,
            "page {page}: {changed_inside}/{area}"
        );
        let wide = region(&before, rect, 0.01);
        let total = changed_pixels(&before, &after, None);
        let in_wide = changed_pixels(&before, &after, Some(wide));
        assert_eq!(
            total, in_wide,
            "page {page} changed pixels outside the rectangle"
        );
    }
}

fn kinds() -> Vec<(&'static str, AnnotationKind, f64, [f64; 4])> {
    vec![
        (
            "ink",
            AnnotationKind::Ink {
                strokes: vec![vec![[0.2, 0.2], [0.3, 0.25], [0.4, 0.2], [0.5, 0.3]]],
            },
            3.0,
            [0.2, 0.2, 0.3, 0.1],
        ),
        (
            "line",
            AnnotationKind::Line {
                from: [0.2, 0.6],
                to: [0.7, 0.7],
            },
            3.0,
            [0.2, 0.6, 0.5, 0.1],
        ),
        (
            "arrow",
            AnnotationKind::Arrow {
                from: [0.2, 0.8],
                to: [0.7, 0.8],
            },
            3.0,
            [0.2, 0.78, 0.5, 0.04],
        ),
        (
            "rectangle",
            AnnotationKind::Rectangle {
                rect: [0.3, 0.35, 0.3, 0.1],
            },
            3.0,
            [0.3, 0.35, 0.3, 0.1],
        ),
        (
            "ellipse",
            AnnotationKind::Ellipse {
                rect: [0.3, 0.5, 0.3, 0.1],
            },
            3.0,
            [0.3, 0.5, 0.3, 0.1],
        ),
        (
            "text",
            AnnotationKind::Text {
                rect: [0.2, 0.1, 0.5, 0.08],
                text: "Hello (world) \\ test".into(),
                font_size: 14.0,
            },
            1.0,
            [0.2, 0.1, 0.5, 0.08],
        ),
    ]
}

#[test]
fn every_annotation_kind_renders_and_stays_inside_its_box_on_rotated_pages() {
    for page in 0..4u64 {
        for (name, kind, width, bounds) in kinds() {
            let (_dir, out) = write("rotated_pages.pdf", &[annotation(page, kind, width, 1.0)]);
            let before = render(&fixture("rotated_pages.pdf"), page as usize, 500);
            let after = render(&out, page as usize, 500);
            let total = changed_pixels(&before, &after, None);
            assert!(total > 20, "{name} page {page} drew nothing");
            let wide = region(&before, bounds, 0.03);
            let inside = changed_pixels(&before, &after, Some(wide));
            assert_eq!(total, inside, "{name} page {page} drew outside its box");
        }
    }
}

#[test]
fn white_annotation_and_opacity_change_pixels_as_expected() {
    let rect = AnnotationKind::Rectangle {
        rect: [0.1, 0.4, 0.8, 0.1],
    };
    let mut white = annotation(0, rect.clone(), 6.0, 1.0);
    white.color = AnnotationColor::White;
    let (_d1, out_white) = write("plain_a4_3pages.pdf", &[white]);
    let (_d2, out_faint) = write("plain_a4_3pages.pdf", &[annotation(0, rect, 6.0, 0.05)]);
    let base = render(&fixture("plain_a4_3pages.pdf"), 0, 400);
    assert!(changed_pixels(&base, &render(&out_white, 0, 400), None) < 5000);
    let faint = render(&out_faint, 0, 400);
    assert_eq!(
        changed_pixels(&base, &faint, None),
        0,
        "5% black must stay below threshold"
    );
}

#[test]
fn annotations_append_to_existing_annots_and_keep_the_file_valid() {
    let (_dir, out) = write(
        "annotated.pdf",
        &[annotation(
            0,
            AnnotationKind::Rectangle {
                rect: [0.1, 0.1, 0.2, 0.2],
            },
            2.0,
            1.0,
        )],
    );
    let document = lopdf::Document::load(&out).unwrap();
    let page = *document.get_pages().get(&1).unwrap();
    let count = document
        .get_page_annotations(page)
        .map(|a| a.len())
        .unwrap_or(0);
    assert_eq!(count, 4);
    let info = full_registry()
        .inspect(&out, &InspectOptions::default())
        .unwrap();
    assert_eq!(info.page_count, 2);
}

#[test]
fn out_of_range_page_is_rejected_and_encrypted_files_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut file = File::create(dir.path().join("x.pdf")).unwrap();
    let bad = annotation(
        9,
        AnnotationKind::Rectangle {
            rect: [0.1, 0.1, 0.2, 0.2],
        },
        1.0,
        1.0,
    );
    assert!(
        LopdfBackend
            .write_annotations(
                &fixture("plain_a4_3pages.pdf"),
                std::slice::from_ref(&bad),
                &mut file
            )
            .is_err()
    );
    assert!(
        LopdfBackend
            .write_annotations(&fixture("encrypted_aes256.pdf"), &[bad], &mut file)
            .is_err()
    );
}

#[test]
fn save_pipeline_places_annotations_on_the_right_reordered_page() {
    let info = full_registry()
        .inspect(&fixture("plain_a4_3pages.pdf"), &InspectOptions::default())
        .unwrap();
    let mut model = DocumentModel::from_info(&fixture("plain_a4_3pages.pdf"), None, &info);
    let last = model.pages[2].id;
    model = document::add_annotation(
        &model,
        annotation(
            last,
            AnnotationKind::Highlight {
                rect: [0.2, 0.7, 0.5, 0.1],
            },
            1.0,
            0.6,
        ),
    )
    .unwrap();
    model = document::move_pages(&model, &[last], 0).unwrap();
    model = document::rotate_pages(&model, &[last], 90).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("saved.pdf");
    document::save_model(
        &full_registry(),
        None,
        &model,
        &SaveRequest {
            destination: &out,
            policy: OverwritePolicy::Refuse,
            only_pages: None,
            temp_dir: dir.path(),
        },
    )
    .unwrap();
    let rotated_source = common::render_with(&fixture("plain_a4_3pages.pdf"), None, 2, 90, 300);
    let first = render(&out, 0, 300);
    assert_eq!(
        (first.width, first.height),
        (rotated_source.width, rotated_source.height)
    );
    assert!(
        changed_pixels(&rotated_source, &first, None) > 100,
        "annotation missing on moved page"
    );
    for page in 1..3 {
        let untouched = render(&fixture("plain_a4_3pages.pdf"), page - 1, 300);
        assert_eq!(
            changed_pixels(&untouched, &render(&out, page, 300), None),
            0
        );
    }
}

#[test]
fn search_returns_normalised_rectangles_that_cover_the_text() {
    let backend = pdfium();
    let hits = backend
        .search(&SearchRequest {
            source: SourceSpec::new(fixture("plain_a4_3pages.pdf")),
            pages: vec![(0, 0), (1, 0), (2, 0)],
            query: "page 2".into(),
            match_case: false,
        })
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].page, 1);
    let rect = hits[0].rects[0];
    let raster = render(&fixture("plain_a4_3pages.pdf"), 1, 500);
    let area = region(&raster, rect, 0.0);
    assert!(
        raster.dark_count(Some(area)) > 200,
        "rectangle misses the text"
    );
    let case_sensitive = backend
        .search(&SearchRequest {
            source: SourceSpec::new(fixture("plain_a4_3pages.pdf")),
            pages: vec![(0, 0)],
            query: "page 1".into(),
            match_case: true,
        })
        .unwrap();
    assert!(case_sensitive.is_empty());
}

#[test]
fn search_rectangles_follow_rotation() {
    let backend = pdfium();
    for (index, extra) in [(1usize, 0u16), (3, 0), (0, 90)] {
        let hits = backend
            .search(&SearchRequest {
                source: SourceSpec::new(fixture("rotated_pages.pdf")),
                pages: vec![(index, extra)],
                query: "Page".into(),
                match_case: true,
            })
            .unwrap();
        assert_eq!(hits.len(), 1, "page {index}");
        let raster = common::render_with(&fixture("rotated_pages.pdf"), None, index, extra, 500);
        let area = region(&raster, hits[0].rects[0], 0.0);
        assert!(
            raster.dark_count(Some(area)) > 100,
            "page {index} rotation {extra}"
        );
    }
}

#[test]
fn render_rejects_bad_requests_gracefully() {
    let backend = pdfium();
    let request =
        |page: usize, name: &str, password: Option<&str>| pagehog_core::engine::RenderRequest {
            source: SourceSpec {
                path: fixture(name),
                password: password.map(str::to_string),
            },
            page,
            extra_rotation: 0,
            width_px: 100,
        };
    assert!(
        backend
            .render_page(&request(99, "plain_a4_3pages.pdf", None))
            .is_err()
    );
    assert!(
        backend
            .render_page(&request(0, "not_a_pdf.pdf", None))
            .is_err()
    );
    assert!(matches!(
        backend.render_page(&request(0, "encrypted_aes256.pdf", None)),
        Err(pagehog_core::AppError::PasswordRequired)
    ));
    assert!(matches!(
        backend.render_page(&request(0, "encrypted_aes256.pdf", Some("nope"))),
        Err(pagehog_core::AppError::IncorrectPassword)
    ));
    let huge = backend
        .render_page(&pagehog_core::engine::RenderRequest {
            width_px: 100_000,
            ..request(2, "unusual_boxes.pdf", None)
        })
        .unwrap();
    assert!(u64::from(huge.width) * u64::from(huge.height) <= 48_000_000);
}
