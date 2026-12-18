use std::collections::HashSet;

use crate::error::{AppError, Result};
use crate::model::{Annotation, validate_annotation};
use crate::session::{DocumentModel, PageRef};

fn id_set(model: &DocumentModel, ids: &[u64]) -> Result<HashSet<u64>> {
    if ids.is_empty() {
        return Err(AppError::InvalidInput("no pages selected".into()));
    }
    let set: HashSet<u64> = ids.iter().copied().collect();
    for id in &set {
        model.find(*id)?;
    }
    Ok(set)
}

pub fn move_pages(model: &DocumentModel, ids: &[u64], to: usize) -> Result<DocumentModel> {
    let selected = id_set(model, ids)?;
    let mut next = model.clone();
    let (moving, mut staying): (Vec<PageRef>, Vec<PageRef>) = next
        .pages
        .iter()
        .partition(|page| selected.contains(&page.id));
    let at = to.min(staying.len());
    staying.splice(at..at, moving);
    next.pages = staying;
    Ok(next)
}

pub fn delete_pages(model: &DocumentModel, ids: &[u64]) -> Result<DocumentModel> {
    let selected = id_set(model, ids)?;
    if selected.len() >= model.pages.len() {
        return Err(AppError::InvalidInput(
            "a document needs at least one page".into(),
        ));
    }
    let mut next = model.clone();
    next.pages.retain(|page| !selected.contains(&page.id));
    next.annotations
        .retain(|annotation| !selected.contains(&annotation.page));
    Ok(next)
}

pub fn rotate_pages(model: &DocumentModel, ids: &[u64], degrees: i32) -> Result<DocumentModel> {
    if degrees % 90 != 0 {
        return Err(AppError::InvalidInput(
            "rotation must be a multiple of 90".into(),
        ));
    }
    let selected = id_set(model, ids)?;
    let mut next = model.clone();
    for page in next.pages.iter_mut().filter(|p| selected.contains(&p.id)) {
        page.extra_rotation = (i32::from(page.extra_rotation) + degrees).rem_euclid(360) as u16;
    }
    Ok(next)
}

pub fn duplicate_pages(model: &DocumentModel, ids: &[u64]) -> Result<DocumentModel> {
    let selected = id_set(model, ids)?;
    let mut next = model.clone();
    let copies: Vec<PageRef> = model
        .pages
        .iter()
        .filter(|page| selected.contains(&page.id))
        .copied()
        .collect();
    let last = model
        .pages
        .iter()
        .rposition(|page| selected.contains(&page.id))
        .map_or(next.pages.len(), |index| index + 1);
    let fresh: Vec<PageRef> = copies
        .into_iter()
        .map(|mut page| {
            page.id = next.fresh_id();
            page
        })
        .collect();
    next.pages.splice(last..last, fresh);
    Ok(next)
}

pub fn insert_pages(
    model: &DocumentModel,
    source: usize,
    pages: &[usize],
    at: usize,
) -> Result<DocumentModel> {
    let info = model
        .sources
        .get(source)
        .ok_or_else(|| AppError::NotFound(format!("source {source}")))?;
    if pages.is_empty() || pages.iter().any(|page| *page >= info.pages.len()) {
        return Err(AppError::InvalidInput("invalid pages to insert".into()));
    }
    let mut next = model.clone();
    let fresh: Vec<PageRef> = pages
        .iter()
        .map(|page| PageRef {
            id: next.fresh_id(),
            source,
            page: *page,
            extra_rotation: 0,
        })
        .collect();
    let position = at.min(next.pages.len());
    next.pages.splice(position..position, fresh);
    Ok(next)
}

pub fn add_annotation(model: &DocumentModel, mut annotation: Annotation) -> Result<DocumentModel> {
    validate_annotation(&annotation)?;
    model.find(annotation.page)?;
    let mut next = model.clone();
    annotation.id = next.fresh_id();
    next.annotations.push(annotation);
    Ok(next)
}

pub fn remove_annotations(model: &DocumentModel, ids: &[u64]) -> Result<DocumentModel> {
    let set: HashSet<u64> = ids.iter().copied().collect();
    if !model.annotations.iter().any(|a| set.contains(&a.id)) {
        return Err(AppError::NotFound("annotation".into()));
    }
    let mut next = model.clone();
    next.annotations.retain(|a| !set.contains(&a.id));
    Ok(next)
}

pub fn replace_annotation(model: &DocumentModel, annotation: Annotation) -> Result<DocumentModel> {
    validate_annotation(&annotation)?;
    model.find(annotation.page)?;
    let mut next = model.clone();
    let slot = next
        .annotations
        .iter_mut()
        .find(|existing| existing.id == annotation.id)
        .ok_or_else(|| AppError::NotFound("annotation".into()))?;
    *slot = annotation;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{DocumentInfo, PageInfo};
    use crate::model::{AnnotationColor, AnnotationKind};
    use std::path::Path;

    fn model(count: usize) -> DocumentModel {
        let pages = (0..count)
            .map(|index| PageInfo {
                index,
                width_pt: 100.0,
                height_pt: 200.0,
                rotation: 0,
                media_box: [0.0, 0.0, 100.0, 200.0],
                crop_box: None,
            })
            .collect();
        let info = DocumentInfo {
            backend: "t".into(),
            page_count: count,
            encrypted: false,
            repaired: false,
            pdf_version: "1.7".into(),
            pages,
        };
        DocumentModel::from_info(Path::new("a.pdf"), None, &info)
    }

    fn order(m: &DocumentModel) -> Vec<usize> {
        m.pages.iter().map(|p| p.page).collect()
    }

    fn ids(m: &DocumentModel, pages: &[usize]) -> Vec<u64> {
        pages.iter().map(|p| m.pages[*p].id).collect()
    }

    #[test]
    fn move_places_block_at_position_among_remaining_pages() {
        let m = model(5);
        let moved = move_pages(&m, &ids(&m, &[0, 1]), 3).unwrap();
        assert_eq!(order(&moved), [2, 3, 4, 0, 1]);
        let moved = move_pages(&m, &ids(&m, &[4]), 0).unwrap();
        assert_eq!(order(&moved), [4, 0, 1, 2, 3]);
        let moved = move_pages(&m, &ids(&m, &[1, 3]), 99).unwrap();
        assert_eq!(order(&moved), [0, 2, 4, 1, 3]);
    }

    #[test]
    fn delete_removes_pages_and_their_annotations_but_never_everything() {
        let m = model(3);
        let a = Annotation {
            id: 0,
            page: m.pages[1].id,
            kind: AnnotationKind::Rectangle {
                rect: [0.1, 0.1, 0.2, 0.2],
            },
            color: AnnotationColor::Black,
            width: 1.0,
            opacity: 1.0,
        };
        let m = add_annotation(&m, a).unwrap();
        let deleted = delete_pages(&m, &ids(&m, &[1])).unwrap();
        assert_eq!(order(&deleted), [0, 2]);
        assert!(deleted.annotations.is_empty());
        assert!(delete_pages(&m, &ids(&m, &[0, 1, 2])).is_err());
    }

    #[test]
    fn rotate_accumulates_and_wraps() {
        let m = model(2);
        let once = rotate_pages(&m, &ids(&m, &[0]), 90).unwrap();
        let twice = rotate_pages(&once, &ids(&once, &[0]), -180).unwrap();
        assert_eq!(twice.pages[0].extra_rotation, 270);
        assert_eq!(twice.pages[1].extra_rotation, 0);
        assert_eq!(once.page_view(&once.pages[0]).width_pt, 200.0);
        assert!(rotate_pages(&m, &ids(&m, &[0]), 45).is_err());
    }

    #[test]
    fn duplicate_inserts_after_the_last_selected_with_new_ids() {
        let m = model(4);
        let d = duplicate_pages(&m, &ids(&m, &[0, 2])).unwrap();
        assert_eq!(order(&d), [0, 1, 2, 0, 2, 3]);
        let unique: HashSet<u64> = d.pages.iter().map(|p| p.id).collect();
        assert_eq!(unique.len(), 6);
    }

    #[test]
    fn insert_validates_source_and_pages() {
        let m = model(2);
        let i = insert_pages(&m, 0, &[1, 0], 1).unwrap();
        assert_eq!(order(&i), [0, 1, 0, 1]);
        assert!(insert_pages(&m, 0, &[9], 0).is_err());
        assert!(insert_pages(&m, 3, &[0], 0).is_err());
    }

    #[test]
    fn unknown_pages_are_rejected() {
        let m = model(2);
        assert!(move_pages(&m, &[9999], 0).is_err());
        assert!(rotate_pages(&m, &[], 90).is_err());
    }
}
