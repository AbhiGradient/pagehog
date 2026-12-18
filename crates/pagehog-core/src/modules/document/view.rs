use std::collections::HashMap;

use serde::Serialize;

use crate::engine::{EngineRegistry, Operation, RenderRequest, RenderedPage, SearchRequest};
use crate::error::Result;
use crate::session::DocumentModel;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PageHit {
    pub page_id: u64,
    pub rects: Vec<[f64; 4]>,
}

pub fn render(
    registry: &EngineRegistry,
    model: &DocumentModel,
    page_id: u64,
    width_px: u32,
) -> Result<RenderedPage> {
    let page = model.find(page_id)?;
    let source = model.sources[page.source].spec();
    let request = RenderRequest {
        source,
        page: page.page,
        extra_rotation: page.extra_rotation,
        width_px,
    };
    registry.run_with_fallback(Operation::RenderPage, |backend| {
        backend.render_page(&request)
    })
}

pub fn search(
    registry: &EngineRegistry,
    model: &DocumentModel,
    query: &str,
    match_case: bool,
) -> Result<Vec<PageHit>> {
    let mut by_source: HashMap<usize, Vec<(u64, usize, u16)>> = HashMap::new();
    for page in &model.pages {
        by_source
            .entry(page.source)
            .or_default()
            .push((page.id, page.page, page.extra_rotation));
    }
    let mut hits = Vec::new();
    for (source, pages) in by_source {
        let request = SearchRequest {
            source: model.sources[source].spec(),
            pages: pages
                .iter()
                .map(|(_, page, rotation)| (*page, *rotation))
                .collect(),
            query: query.to_string(),
            match_case,
        };
        let found = registry
            .run_with_fallback(Operation::ExtractText, |backend| backend.search(&request))?;
        hits.extend(found.into_iter().filter_map(|hit| {
            pages.get(hit.page).map(|(page_id, _, _)| PageHit {
                page_id: *page_id,
                rects: hit.rects,
            })
        }));
    }
    let order: HashMap<u64, usize> = model
        .pages
        .iter()
        .enumerate()
        .map(|(index, page)| (page.id, index))
        .collect();
    hits.sort_by_key(|hit| order.get(&hit.page_id).copied().unwrap_or(usize::MAX));
    Ok(hits)
}
