mod annotation;
mod geometry;

pub use annotation::{Annotation, AnnotationColor, AnnotationKind, validate_annotation};
pub use geometry::{PageGeometry, fit_matrix};
