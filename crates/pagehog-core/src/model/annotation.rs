use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationColor {
    Black,
    White,
}

impl AnnotationColor {
    pub fn components(self) -> [f64; 3] {
        match self {
            Self::Black => [0.0, 0.0, 0.0],
            Self::White => [1.0, 1.0, 1.0],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AnnotationKind {
    Ink {
        strokes: Vec<Vec<[f64; 2]>>,
    },
    Highlight {
        rect: [f64; 4],
    },
    Line {
        from: [f64; 2],
        to: [f64; 2],
    },
    Arrow {
        from: [f64; 2],
        to: [f64; 2],
    },
    Rectangle {
        rect: [f64; 4],
    },
    Ellipse {
        rect: [f64; 4],
    },
    Text {
        rect: [f64; 4],
        text: String,
        font_size: f64,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Annotation {
    #[serde(default)]
    pub id: u64,
    pub page: u64,
    pub kind: AnnotationKind,
    pub color: AnnotationColor,
    pub width: f64,
    pub opacity: f64,
}

fn unit(value: f64) -> bool {
    value.is_finite() && (-0.5..=1.5).contains(&value)
}

pub fn validate_annotation(annotation: &Annotation) -> Result<()> {
    let bad = |what: &str| Err(AppError::InvalidInput(format!("annotation {what}")));
    if !(0.0..=200.0).contains(&annotation.width) || !annotation.width.is_finite() {
        return bad("width is out of range");
    }
    if !(0.01..=1.0).contains(&annotation.opacity) {
        return bad("opacity is out of range");
    }
    let points_ok = |points: &[[f64; 2]]| points.iter().all(|p| unit(p[0]) && unit(p[1]));
    let rect_ok = |r: &[f64; 4]| r.iter().all(|v| v.is_finite()) && unit(r[0]) && unit(r[1]);
    let valid = match &annotation.kind {
        AnnotationKind::Ink { strokes } => {
            !strokes.is_empty()
                && strokes.len() <= 10_000
                && strokes.iter().all(|s| !s.is_empty() && points_ok(s))
        }
        AnnotationKind::Line { from, to } | AnnotationKind::Arrow { from, to } => {
            points_ok(&[*from, *to])
        }
        AnnotationKind::Highlight { rect }
        | AnnotationKind::Rectangle { rect }
        | AnnotationKind::Ellipse { rect } => rect_ok(rect) && rect[2] > 0.0 && rect[3] > 0.0,
        AnnotationKind::Text {
            rect,
            text,
            font_size,
        } => {
            rect_ok(rect)
                && rect[2] > 0.0
                && rect[3] > 0.0
                && !text.trim().is_empty()
                && text.len() <= 10_000
                && (4.0..=200.0).contains(font_size)
        }
    };
    if valid {
        Ok(())
    } else {
        bad("geometry is invalid")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Annotation {
        Annotation {
            id: 0,
            page: 0,
            kind: AnnotationKind::Rectangle {
                rect: [0.1, 0.1, 0.2, 0.2],
            },
            color: AnnotationColor::Black,
            width: 2.0,
            opacity: 1.0,
        }
    }

    #[test]
    fn valid_annotation_passes() {
        assert!(validate_annotation(&rect()).is_ok());
    }

    #[test]
    fn invalid_values_are_rejected() {
        let mut a = rect();
        a.opacity = 0.0;
        assert!(validate_annotation(&a).is_err());
        let mut a = rect();
        a.kind = AnnotationKind::Rectangle {
            rect: [0.1, f64::NAN, 0.2, 0.2],
        };
        assert!(validate_annotation(&a).is_err());
        let mut a = rect();
        a.kind = AnnotationKind::Ink { strokes: vec![] };
        assert!(validate_annotation(&a).is_err());
        let mut a = rect();
        a.kind = AnnotationKind::Text {
            rect: [0.1, 0.1, 0.2, 0.2],
            text: "  ".into(),
            font_size: 12.0,
        };
        assert!(validate_annotation(&a).is_err());
    }
}
