mod capabilities;
mod info;
mod lopdf_annotations;
mod lopdf_backend;
mod ops;
mod pdfium_backend;
mod registry;

use std::fs::File;
use std::path::Path;

pub use capabilities::{Capabilities, Operation, Support};
pub use info::{DocumentInfo, InspectOptions, PageInfo};
pub use lopdf_backend::LopdfBackend;
pub use ops::{
    AssembleRequest, ComposeRequest, PageSpec, Placement, RenderRequest, RenderedPage, SearchHit,
    SearchRequest, Sheet, SourceSpec,
};
pub use pdfium_backend::PdfiumBackend;
pub use registry::{BackendDescription, EngineRegistry};

use crate::error::{AppError, Result};
use crate::model::Annotation;

fn unsupported<T>(backend: &str, operation: &str) -> Result<T> {
    Err(AppError::Unsupported(format!(
        "{backend} does not implement {operation}"
    )))
}

pub trait PdfBackend: Send + Sync {
    fn id(&self) -> &'static str;
    fn capabilities(&self) -> Capabilities;
    fn inspect(&self, path: &Path, options: &InspectOptions) -> Result<DocumentInfo>;

    fn render_page(&self, _request: &RenderRequest) -> Result<RenderedPage> {
        unsupported(self.id(), "page rendering")
    }

    fn search(&self, _request: &SearchRequest) -> Result<Vec<SearchHit>> {
        unsupported(self.id(), "text search")
    }

    fn assemble(&self, _request: &AssembleRequest, _output: &mut File) -> Result<()> {
        unsupported(self.id(), "page assembly")
    }

    fn compose(&self, _request: &ComposeRequest, _output: &mut File) -> Result<()> {
        unsupported(self.id(), "page composition")
    }

    fn write_annotations(
        &self,
        _source: &Path,
        _annotations: &[Annotation],
        _output: &mut File,
    ) -> Result<()> {
        unsupported(self.id(), "annotation writing")
    }
}
