use std::fmt::Write as _;

use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};

use super::lopdf_backend::PageGeometryProbe;
use crate::error::{AppError, Result};
use crate::model::{Annotation, AnnotationKind, PageGeometry};

const ARROW_HEAD_FACTOR: f64 = 5.0;

fn num(value: f64) -> Object {
    Object::Real(value as f32)
}

fn name(value: &str) -> Object {
    Object::Name(value.as_bytes().to_vec())
}

fn array(values: &[f64]) -> Object {
    Object::Array(values.iter().map(|v| num(*v)).collect())
}

fn fmt(value: f64) -> String {
    let text = format!("{value:.3}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-" {
        "0".into()
    } else {
        trimmed.into()
    }
}

struct Built {
    rect: [f64; 4],
    content: String,
    subtype: &'static str,
    extra: Vec<(&'static str, Object)>,
    multiply: bool,
    uses_font: bool,
}

fn bounds(points: &[[f64; 2]], pad: f64) -> [f64; 4] {
    let mut rect = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in points {
        rect[0] = rect[0].min(p[0]);
        rect[1] = rect[1].min(p[1]);
        rect[2] = rect[2].max(p[0]);
        rect[3] = rect[3].max(p[1]);
    }
    [rect[0] - pad, rect[1] - pad, rect[2] + pad, rect[3] + pad]
}

fn color_ops(annotation: &Annotation) -> String {
    let [r, g, b] = annotation.color.components();
    format!(
        "{} {} {} RG {} {} {} rg\n",
        fmt(r),
        fmt(g),
        fmt(b),
        fmt(r),
        fmt(g),
        fmt(b)
    )
}

fn stroke_header(annotation: &Annotation) -> String {
    format!(
        "/G gs\n{}{} w 1 J 1 j\n",
        color_ops(annotation),
        fmt(annotation.width)
    )
}

fn arrow_head(from: [f64; 2], to: [f64; 2], width: f64) -> [[f64; 2]; 2] {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dy).max(1e-6);
    let (ux, uy) = (dx / length, dy / length);
    let size = (width * ARROW_HEAD_FACTOR).max(8.0).min(length);
    let angle = 28.0_f64.to_radians();
    let rotate = |sign: f64| {
        let (sin, cos) = (sign * angle).sin_cos();
        let (rx, ry) = (ux * cos - uy * sin, ux * sin + uy * cos);
        [to[0] - rx * size, to[1] - ry * size]
    };
    [rotate(1.0), rotate(-1.0)]
}

fn encode_winansi(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        let code = ch as u32;
        let byte = if code == 0x20ac {
            Some(0x80)
        } else if (0x20..0x7f).contains(&code) || (0xa0..=0xff).contains(&code) {
            Some(code as u8)
        } else {
            None
        };
        match byte {
            Some(b'\\') => out.push_str("\\\\"),
            Some(b'(') => out.push_str("\\("),
            Some(b')') => out.push_str("\\)"),
            Some(b) if (0x20..0x7f).contains(&b) => out.push(b as char),
            Some(b) => {
                let _ = write!(out, "\\{b:03o}");
            }
            None => out.push('?'),
        }
    }
    out
}

fn build(annotation: &Annotation, geometry: &PageGeometry) -> Option<Built> {
    let user = |p: [f64; 2]| geometry.to_user(p[0], p[1]);
    let half = annotation.width / 2.0;
    match &annotation.kind {
        AnnotationKind::Ink { strokes } => {
            let mapped: Vec<Vec<[f64; 2]>> = strokes
                .iter()
                .map(|stroke| stroke.iter().map(|p| user(*p)).collect())
                .collect();
            let all: Vec<[f64; 2]> = mapped.iter().flatten().copied().collect();
            let mut content = stroke_header(annotation);
            let mut ink_list = Vec::new();
            for stroke in &mapped {
                let first = stroke.first()?;
                let _ = writeln!(content, "{} {} m", fmt(first[0]), fmt(first[1]));
                if stroke.len() == 1 {
                    let _ = writeln!(content, "{} {} l", fmt(first[0]), fmt(first[1]));
                }
                for p in &stroke[1..] {
                    let _ = writeln!(content, "{} {} l", fmt(p[0]), fmt(p[1]));
                }
                content.push_str("S\n");
                ink_list.push(Object::Array(
                    stroke.iter().flat_map(|p| [num(p[0]), num(p[1])]).collect(),
                ));
            }
            Some(Built {
                rect: bounds(&all, half + 1.0),
                content,
                subtype: "Ink",
                extra: vec![("InkList", Object::Array(ink_list))],
                multiply: false,
                uses_font: false,
            })
        }
        AnnotationKind::Highlight { rect } => {
            let r = geometry.rect_to_user(*rect);
            let [r0, g0, b0] = annotation.color.components();
            let content = format!(
                "/G gs\n{} {} {} rg\n{} {} {} {} re f\n",
                fmt(r0),
                fmt(g0),
                fmt(b0),
                fmt(r[0]),
                fmt(r[1]),
                fmt(r[2] - r[0]),
                fmt(r[3] - r[1])
            );
            Some(Built {
                rect: r,
                content,
                subtype: "Highlight",
                extra: vec![(
                    "QuadPoints",
                    array(&[r[0], r[3], r[2], r[3], r[0], r[1], r[2], r[1]]),
                )],
                multiply: true,
                uses_font: false,
            })
        }
        AnnotationKind::Line { from, to } | AnnotationKind::Arrow { from, to } => {
            let (a, b) = (user(*from), user(*to));
            let is_arrow = matches!(annotation.kind, AnnotationKind::Arrow { .. });
            let mut content = stroke_header(annotation);
            let _ = writeln!(
                content,
                "{} {} m {} {} l S",
                fmt(a[0]),
                fmt(a[1]),
                fmt(b[0]),
                fmt(b[1])
            );
            let mut points = vec![a, b];
            if is_arrow {
                for tip in arrow_head(a, b, annotation.width) {
                    let _ = writeln!(
                        content,
                        "{} {} m {} {} l S",
                        fmt(b[0]),
                        fmt(b[1]),
                        fmt(tip[0]),
                        fmt(tip[1])
                    );
                    points.push(tip);
                }
            }
            Some(Built {
                rect: bounds(&points, half + 1.0),
                content,
                subtype: "Line",
                extra: vec![
                    ("L", array(&[a[0], a[1], b[0], b[1]])),
                    (
                        "LE",
                        Object::Array(vec![
                            name("None"),
                            name(if is_arrow { "OpenArrow" } else { "None" }),
                        ]),
                    ),
                ],
                multiply: false,
                uses_font: false,
            })
        }
        AnnotationKind::Rectangle { rect } => {
            let r = geometry.rect_to_user(*rect);
            let mut content = stroke_header(annotation);
            let _ = writeln!(
                content,
                "{} {} {} {} re S",
                fmt(r[0]),
                fmt(r[1]),
                fmt(r[2] - r[0]),
                fmt(r[3] - r[1])
            );
            Some(Built {
                rect: [r[0] - half, r[1] - half, r[2] + half, r[3] + half],
                content,
                subtype: "Square",
                extra: vec![],
                multiply: false,
                uses_font: false,
            })
        }
        AnnotationKind::Ellipse { rect } => {
            let r = geometry.rect_to_user(*rect);
            let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
            let (rx, ry) = ((r[2] - r[0]) / 2.0, (r[3] - r[1]) / 2.0);
            let k = 0.552_284_749_8;
            let mut content = stroke_header(annotation);
            let _ = writeln!(content, "{} {} m", fmt(cx + rx), fmt(cy));
            let curve = |c: &mut String, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64| {
                let _ = writeln!(
                    c,
                    "{} {} {} {} {} {} c",
                    fmt(x1),
                    fmt(y1),
                    fmt(x2),
                    fmt(y2),
                    fmt(x3),
                    fmt(y3)
                );
            };
            curve(
                &mut content,
                cx + rx,
                cy + k * ry,
                cx + k * rx,
                cy + ry,
                cx,
                cy + ry,
            );
            curve(
                &mut content,
                cx - k * rx,
                cy + ry,
                cx - rx,
                cy + k * ry,
                cx - rx,
                cy,
            );
            curve(
                &mut content,
                cx - rx,
                cy - k * ry,
                cx - k * rx,
                cy - ry,
                cx,
                cy - ry,
            );
            curve(
                &mut content,
                cx + k * rx,
                cy - ry,
                cx + rx,
                cy - k * ry,
                cx + rx,
                cy,
            );
            content.push_str("S\n");
            Some(Built {
                rect: [r[0] - half, r[1] - half, r[2] + half, r[3] + half],
                content,
                subtype: "Circle",
                extra: vec![],
                multiply: false,
                uses_font: false,
            })
        }
        AnnotationKind::Text {
            rect,
            text,
            font_size,
        } => {
            let r = geometry.rect_to_user(*rect);
            let (display_width, display_height) = geometry.display_size();
            let origin_u = rect[0] + 2.0 / display_width;
            let origin_v = rect[1];
            let delta = 1e-4;
            let p0 = geometry.to_user(origin_u, origin_v);
            let px = geometry.to_user(origin_u + delta, origin_v);
            let py = geometry.to_user(origin_u, origin_v + delta);
            let norm = |a: [f64; 2], b: [f64; 2]| {
                let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
                let length = dx.hypot(dy).max(1e-12);
                (dx / length, dy / length)
            };
            let ex = norm(px, p0);
            let down = norm(py, p0);
            let up = (-down.0, -down.1);
            let line_height = font_size * 1.2;
            let mut content = String::new();
            content.push_str(&format!(
                "/G gs\n{}BT\n/Helv {} Tf\n",
                color_ops(annotation),
                fmt(*font_size)
            ));
            for (index, line) in text.lines().enumerate() {
                let offset = font_size * 0.95 + line_height * index as f64;
                let origin = [p0[0] + down.0 * offset, p0[1] + down.1 * offset];
                let _ = writeln!(
                    content,
                    "{} {} {} {} {} {} Tm ({}) Tj",
                    fmt(ex.0),
                    fmt(ex.1),
                    fmt(up.0),
                    fmt(up.1),
                    fmt(origin[0]),
                    fmt(origin[1]),
                    encode_winansi(line)
                );
            }
            content.push_str("ET\n");
            let _ = display_height;
            Some(Built {
                rect: r,
                content,
                subtype: "FreeText",
                extra: vec![
                    ("Contents", Object::string_literal(encode_plain(text))),
                    (
                        "DA",
                        Object::string_literal(format!(
                            "{} /Helv {} Tf",
                            if annotation.color == crate::model::AnnotationColor::White {
                                "1 g"
                            } else {
                                "0 g"
                            },
                            fmt(*font_size)
                        )),
                    ),
                ],
                multiply: false,
                uses_font: true,
            })
        }
    }
}

fn encode_plain(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| if (c as u32) < 256 { c as u8 } else { b'?' })
        .collect()
}

fn helvetica(document: &mut Document) -> ObjectId {
    document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    })
}

fn push_annotation(
    document: &mut Document,
    page_id: ObjectId,
    annotation_id: ObjectId,
) -> Result<()> {
    let existing = document
        .get_dictionary(page_id)
        .map_err(|e| AppError::InvalidPdf(e.to_string()))?
        .get(b"Annots")
        .ok()
        .cloned();
    match existing {
        Some(Object::Reference(array_id)) => {
            if let Ok(Object::Array(items)) = document.get_object_mut(array_id) {
                items.push(Object::Reference(annotation_id));
                return Ok(());
            }
        }
        Some(Object::Array(mut items)) => {
            items.push(Object::Reference(annotation_id));
            set_annots(document, page_id, Object::Array(items))?;
            return Ok(());
        }
        _ => {}
    }
    set_annots(
        document,
        page_id,
        Object::Array(vec![Object::Reference(annotation_id)]),
    )
}

fn set_annots(document: &mut Document, page_id: ObjectId, value: Object) -> Result<()> {
    document
        .get_dictionary_mut(page_id)
        .map_err(|e| AppError::InvalidPdf(e.to_string()))?
        .set("Annots", value);
    Ok(())
}

pub fn write(
    document: &mut Document,
    probes: &[PageGeometryProbe],
    annotations: &[Annotation],
) -> Result<usize> {
    let pages: Vec<ObjectId> = document.get_pages().into_values().collect();
    let mut font: Option<ObjectId> = None;
    let mut written = 0;
    for annotation in annotations {
        let index = annotation.page as usize;
        let page_id = *pages
            .get(index)
            .ok_or_else(|| AppError::InvalidInput(format!("page {index} does not exist")))?;
        let geometry = probes
            .get(index)
            .ok_or_else(|| AppError::InvalidInput(format!("page {index} does not exist")))?
            .geometry;
        let Some(built) = build(annotation, &geometry) else {
            continue;
        };
        let mut gs = dictionary! {
            "Type" => "ExtGState",
            "CA" => num(annotation.opacity),
            "ca" => num(annotation.opacity),
        };
        if built.multiply {
            gs.set("BM", name("Multiply"));
        }
        let mut resources = dictionary! { "ExtGState" => dictionary! { "G" => gs } };
        if built.uses_font {
            let font_id = *font.get_or_insert_with(|| helvetica(document));
            resources.set("Font", dictionary! { "Helv" => Object::Reference(font_id) });
        }
        let appearance = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Form",
                "BBox" => array(&built.rect),
                "Resources" => resources,
            },
            built.content.into_bytes(),
        );
        let appearance_id = document.add_object(Object::Stream(appearance));
        let color = annotation.color.components();
        let mut dict = Dictionary::new();
        dict.set("Type", name("Annot"));
        dict.set("Subtype", name(built.subtype));
        dict.set("Rect", array(&built.rect));
        dict.set("F", Object::Integer(4));
        dict.set("C", array(&color));
        dict.set("CA", num(annotation.opacity));
        dict.set(
            "NM",
            Object::string_literal(format!("pagehog-{}", annotation.id)),
        );
        dict.set(
            "BS",
            dictionary! { "Type" => "Border", "W" => num(annotation.width), "S" => "S" },
        );
        dict.set(
            "AP",
            dictionary! { "N" => Object::Reference(appearance_id) },
        );
        for (key, value) in built.extra {
            dict.set(key, value);
        }
        let annotation_id = document.add_object(Object::Dictionary(dict));
        push_annotation(document, page_id, annotation_id)?;
        written += 1;
    }
    Ok(written)
}
