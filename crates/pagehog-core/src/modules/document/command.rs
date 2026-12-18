use serde::{Deserialize, Serialize};

use super::ops;
use crate::engine::DocumentInfo;
use crate::error::{AppError, Result};
use crate::history::HistoryState;
use crate::model::Annotation;
use crate::session::{DocumentModel, PageView};

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EditCommand {
    MovePages {
        ids: Vec<u64>,
        to: usize,
    },
    DeletePages {
        ids: Vec<u64>,
    },
    RotatePages {
        ids: Vec<u64>,
        degrees: i32,
    },
    DuplicatePages {
        ids: Vec<u64>,
    },
    InsertPages {
        path: String,
        password: Option<String>,
        pages: Option<Vec<usize>>,
        at: usize,
    },
    AddAnnotation {
        annotation: Annotation,
    },
    RemoveAnnotations {
        ids: Vec<u64>,
    },
    ReplaceAnnotation {
        annotation: Annotation,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct DocumentState {
    pub pages: Vec<PageView>,
    pub annotations: Vec<Annotation>,
    pub history: HistoryState,
}

fn plural(count: usize, one: &str) -> String {
    if count == 1 {
        format!("{count} {one}")
    } else {
        format!("{count} {one}s")
    }
}

pub fn plan_edit(
    model: &DocumentModel,
    command: EditCommand,
    inserted: Option<&DocumentInfo>,
) -> Result<(String, DocumentModel)> {
    match command {
        EditCommand::MovePages { ids, to } => Ok((
            format!("Move {}", plural(ids.len(), "page")),
            ops::move_pages(model, &ids, to)?,
        )),
        EditCommand::DeletePages { ids } => Ok((
            format!("Delete {}", plural(ids.len(), "page")),
            ops::delete_pages(model, &ids)?,
        )),
        EditCommand::RotatePages { ids, degrees } => Ok((
            format!("Rotate {}", plural(ids.len(), "page")),
            ops::rotate_pages(model, &ids, degrees)?,
        )),
        EditCommand::DuplicatePages { ids } => Ok((
            format!("Duplicate {}", plural(ids.len(), "page")),
            ops::duplicate_pages(model, &ids)?,
        )),
        EditCommand::InsertPages {
            path,
            password,
            pages,
            at,
        } => {
            let info = inserted
                .ok_or_else(|| AppError::Internal("inserted document was not inspected".into()))?;
            let mut next = model.clone();
            let source = next.add_source(path.into(), password, info.pages.clone());
            let chosen = pages.unwrap_or_else(|| (0..info.page_count).collect());
            let count = chosen.len();
            let next = ops::insert_pages(&next, source, &chosen, at)?;
            Ok((format!("Insert {}", plural(count, "page")), next))
        }
        EditCommand::AddAnnotation { annotation } => Ok((
            "Add annotation".into(),
            ops::add_annotation(model, annotation)?,
        )),
        EditCommand::RemoveAnnotations { ids } => Ok((
            "Delete annotation".into(),
            ops::remove_annotations(model, &ids)?,
        )),
        EditCommand::ReplaceAnnotation { annotation } => Ok((
            "Edit annotation".into(),
            ops::replace_annotation(model, annotation)?,
        )),
    }
}

impl DocumentState {
    pub fn new(model: &DocumentModel, history: HistoryState) -> Self {
        Self {
            pages: model.page_views(),
            annotations: model.annotations.clone(),
            history,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::PageInfo;
    use std::path::Path;

    fn info(count: usize) -> DocumentInfo {
        DocumentInfo {
            backend: "t".into(),
            page_count: count,
            encrypted: false,
            repaired: false,
            pdf_version: "1.7".into(),
            pages: (0..count)
                .map(|index| PageInfo {
                    index,
                    width_pt: 100.0,
                    height_pt: 100.0,
                    rotation: 0,
                    media_box: [0.0, 0.0, 100.0, 100.0],
                    crop_box: None,
                })
                .collect(),
        }
    }

    #[test]
    fn insert_adds_a_source_and_pages_and_labels_the_edit() {
        let model = DocumentModel::from_info(Path::new("a.pdf"), None, &info(2));
        let inserted = info(3);
        let (label, next) = plan_edit(
            &model,
            EditCommand::InsertPages {
                path: "b.pdf".into(),
                password: None,
                pages: None,
                at: 1,
            },
            Some(&inserted),
        )
        .unwrap();
        assert_eq!(label, "Insert 3 pages");
        assert_eq!(next.pages.len(), 5);
        assert_eq!(next.sources.len(), 2);
        assert_eq!(model.sources.len(), 1);
    }

    #[test]
    fn commands_deserialize_from_the_ipc_shape() {
        let command: EditCommand =
            serde_json::from_str(r#"{"type":"rotate_pages","ids":[1,2],"degrees":90}"#).unwrap();
        assert!(matches!(
            command,
            EditCommand::RotatePages { degrees: 90, .. }
        ));
    }
}
