use std::collections::HashSet;
use std::fs::File;
use std::path::Path;

use lopdf::{Document, LoadOptions, Object, ObjectId};

use super::PdfBackend;
use super::capabilities::{Capabilities, Operation, Support};
use super::info::{DocumentInfo, InspectOptions, PageInfo};
use super::lopdf_annotations;
use crate::error::{AppError, Result};
use crate::model::{Annotation, PageGeometry};

const DEFAULT_MEDIA_BOX: [f64; 4] = [0.0, 0.0, 612.0, 792.0];
const MAX_INHERITANCE_DEPTH: usize = 64;

pub struct LopdfBackend;

pub struct PageGeometryProbe {
    pub geometry: PageGeometry,
}

impl PdfBackend for LopdfBackend {
    fn id(&self) -> &'static str {
        "lopdf"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::new()
            .with(Operation::Inspect, Support::Full)
            .with(Operation::WriteAnnotations, Support::Full)
    }

    fn write_annotations(
        &self,
        source: &Path,
        annotations: &[Annotation],
        output: &mut File,
    ) -> Result<()> {
        let mut document = Document::load(source).map_err(|error| map_load_error(error, false))?;
        if document.is_encrypted() || document.encryption_state.is_some() {
            return Err(AppError::Unsupported(
                "annotating an encrypted file directly".into(),
            ));
        }
        let probes: Vec<PageGeometryProbe> = document
            .get_pages()
            .into_iter()
            .enumerate()
            .map(|(index, (_, page_id))| {
                let info = page_info(&document, index, page_id);
                let visible = info
                    .crop_box
                    .and_then(|crop| intersect(info.media_box, crop))
                    .unwrap_or(info.media_box);
                PageGeometryProbe {
                    geometry: PageGeometry {
                        visible,
                        rotation: info.rotation,
                    },
                }
            })
            .collect();
        lopdf_annotations::write(&mut document, &probes, annotations)?;
        document
            .save_to(output)
            .map_err(|error| AppError::Internal(error.to_string()))
    }

    fn inspect(&self, path: &Path, options: &InspectOptions) -> Result<DocumentInfo> {
        std::fs::metadata(path)?;
        let load_options = LoadOptions {
            password: options.password.clone(),
            ..LoadOptions::default()
        };
        let document = Document::load_with_options(path, load_options)
            .map_err(|error| map_load_error(error, options.password.is_some()))?;
        describe(&document, options.password.is_some())
    }
}

fn map_load_error(error: lopdf::Error, password_supplied: bool) -> AppError {
    match error {
        lopdf::Error::InvalidPassword if password_supplied => AppError::IncorrectPassword,
        lopdf::Error::InvalidPassword => AppError::PasswordRequired,
        lopdf::Error::IO(io) => AppError::Io(io),
        other => AppError::InvalidPdf(other.to_string()),
    }
}

fn describe(document: &Document, password_supplied: bool) -> Result<DocumentInfo> {
    let mut pages = Vec::new();
    for (position, (_, page_id)) in document.get_pages().into_iter().enumerate() {
        pages.push(page_info(document, position, page_id));
    }
    let encrypted = document.is_encrypted() || document.encryption_state.is_some();
    if encrypted && pages.is_empty() {
        return Err(if password_supplied {
            AppError::IncorrectPassword
        } else {
            AppError::PasswordRequired
        });
    }
    Ok(DocumentInfo {
        backend: "lopdf".to_string(),
        page_count: pages.len(),
        encrypted,
        repaired: document.xref_recovery.is_some(),
        pdf_version: document.version.clone(),
        pages,
    })
}

fn page_info(document: &Document, index: usize, page_id: ObjectId) -> PageInfo {
    let media_box = inherited_box(document, page_id, b"MediaBox").unwrap_or(DEFAULT_MEDIA_BOX);
    let crop_box = inherited_box(document, page_id, b"CropBox");
    let rotation = inherited_rotation(document, page_id);
    let visible = crop_box
        .and_then(|crop| intersect(media_box, crop))
        .unwrap_or(media_box);
    let (width, height) = (visible[2] - visible[0], visible[3] - visible[1]);
    let (width_pt, height_pt) = if rotation % 180 == 90 {
        (height, width)
    } else {
        (width, height)
    };
    PageInfo {
        index,
        width_pt,
        height_pt,
        rotation,
        media_box,
        crop_box,
    }
}

fn inherited<'a>(document: &'a Document, page_id: ObjectId, key: &[u8]) -> Option<&'a Object> {
    let mut visited = HashSet::new();
    let mut current = page_id;
    for _ in 0..MAX_INHERITANCE_DEPTH {
        if !visited.insert(current) {
            return None;
        }
        let dictionary = document.get_dictionary(current).ok()?;
        if let Ok(value) = dictionary.get(key) {
            return document.dereference(value).ok().map(|(_, object)| object);
        }
        current = dictionary.get(b"Parent").ok()?.as_reference().ok()?;
    }
    None
}

fn number(document: &Document, object: &Object) -> Option<f64> {
    match document.dereference(object).ok()?.1 {
        Object::Integer(value) => Some(*value as f64),
        Object::Real(value) => Some(f64::from(*value)),
        _ => None,
    }
}

fn inherited_box(document: &Document, page_id: ObjectId, key: &[u8]) -> Option<[f64; 4]> {
    let array = inherited(document, page_id, key)?.as_array().ok()?;
    if array.len() != 4 {
        return None;
    }
    let mut values = [0.0; 4];
    for (slot, item) in values.iter_mut().zip(array) {
        *slot = number(document, item)?;
    }
    let normalized = [
        values[0].min(values[2]),
        values[1].min(values[3]),
        values[0].max(values[2]),
        values[1].max(values[3]),
    ];
    (normalized[2] > normalized[0] && normalized[3] > normalized[1]).then_some(normalized)
}

fn inherited_rotation(document: &Document, page_id: ObjectId) -> u16 {
    let raw = inherited(document, page_id, b"Rotate")
        .and_then(|object| number(document, object))
        .unwrap_or(0.0) as i64;
    (((raw / 90) * 90).rem_euclid(360)) as u16
}

fn intersect(a: [f64; 4], b: [f64; 4]) -> Option<[f64; 4]> {
    let result = [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ];
    (result[2] > result[0] && result[3] > result[1]).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_is_normalized_to_multiples_of_ninety() {
        for (raw, expected) in [
            (0i64, 0u16),
            (90, 90),
            (-90, 270),
            (450, 90),
            (100, 90),
            (360, 0),
        ] {
            assert_eq!(
                (((raw / 90) * 90).rem_euclid(360)) as u16,
                expected,
                "raw {raw}"
            );
        }
    }

    #[test]
    fn intersection_requires_positive_area() {
        assert_eq!(
            intersect([0.0, 0.0, 100.0, 100.0], [50.0, 50.0, 200.0, 200.0]),
            Some([50.0, 50.0, 100.0, 100.0])
        );
        assert_eq!(
            intersect([0.0, 0.0, 10.0, 10.0], [20.0, 20.0, 30.0, 30.0]),
            None
        );
    }
}
