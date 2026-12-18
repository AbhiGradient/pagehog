use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::engine::{DocumentInfo, PageInfo, PageSpec, SourceSpec};
use crate::error::{AppError, Result};
use crate::model::Annotation;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SourceRef {
    pub path: PathBuf,
    #[serde(skip)]
    pub password: Option<String>,
    pub pages: Vec<PageInfo>,
}

impl SourceRef {
    pub fn spec(&self) -> SourceSpec {
        SourceSpec {
            path: self.path.clone(),
            password: self.password.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PageRef {
    pub id: u64,
    pub source: usize,
    pub page: usize,
    pub extra_rotation: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PageView {
    pub id: u64,
    pub source: usize,
    pub page: usize,
    pub rotation: u16,
    pub width_pt: f64,
    pub height_pt: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocumentModel {
    pub sources: Vec<SourceRef>,
    pub pages: Vec<PageRef>,
    pub annotations: Vec<Annotation>,
    pub next_id: u64,
}

impl DocumentModel {
    pub fn from_info(path: &Path, password: Option<String>, info: &DocumentInfo) -> Self {
        let mut model = Self {
            sources: Vec::new(),
            pages: Vec::new(),
            annotations: Vec::new(),
            next_id: 1,
        };
        let source = model.add_source(path.to_path_buf(), password, info.pages.clone());
        model.append_source_pages(source, info.page_count);
        model
    }

    pub fn fresh_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn add_source(
        &mut self,
        path: PathBuf,
        password: Option<String>,
        pages: Vec<PageInfo>,
    ) -> usize {
        self.sources.push(SourceRef {
            path,
            password,
            pages,
        });
        self.sources.len() - 1
    }

    pub fn append_source_pages(&mut self, source: usize, count: usize) {
        for page in 0..count {
            let id = self.fresh_id();
            self.pages.push(PageRef {
                id,
                source,
                page,
                extra_rotation: 0,
            });
        }
    }

    pub fn position_of(&self, id: u64) -> Option<usize> {
        self.pages.iter().position(|page| page.id == id)
    }

    pub fn page_view(&self, page: &PageRef) -> PageView {
        let info = self
            .sources
            .get(page.source)
            .and_then(|source| source.pages.get(page.page));
        let (width, height) = info.map_or((612.0, 792.0), |i| (i.width_pt, i.height_pt));
        let swapped = page.extra_rotation % 180 == 90;
        PageView {
            id: page.id,
            source: page.source,
            page: page.page,
            rotation: (info.map_or(0, |i| i.rotation) + page.extra_rotation) % 360,
            width_pt: if swapped { height } else { width },
            height_pt: if swapped { width } else { height },
        }
    }

    pub fn page_views(&self) -> Vec<PageView> {
        self.pages.iter().map(|page| self.page_view(page)).collect()
    }

    pub fn find(&self, id: u64) -> Result<&PageRef> {
        self.pages
            .iter()
            .find(|page| page.id == id)
            .ok_or_else(|| AppError::NotFound(format!("page {id}")))
    }

    pub fn page_specs(&self, pages: &[PageRef]) -> Vec<PageSpec> {
        pages
            .iter()
            .map(|page| PageSpec {
                source: page.source,
                page: page.page,
                extra_rotation: page.extra_rotation,
            })
            .collect()
    }

    pub fn source_specs(&self) -> Vec<SourceSpec> {
        self.sources.iter().map(SourceRef::spec).collect()
    }
}
