use serde::Serialize;

use crate::error::{AppError, Result};

pub trait Edit<M>: Send {
    fn label(&self) -> String;
    fn apply(&mut self, model: &mut M) -> Result<()>;
    fn revert(&mut self, model: &mut M) -> Result<()>;
}

pub struct CompositeEdit<M> {
    label: String,
    children: Vec<Box<dyn Edit<M>>>,
}

impl<M> CompositeEdit<M> {
    pub fn new(label: impl Into<String>, children: Vec<Box<dyn Edit<M>>>) -> Self {
        Self {
            label: label.into(),
            children,
        }
    }
}

impl<M> Edit<M> for CompositeEdit<M> {
    fn label(&self) -> String {
        self.label.clone()
    }

    fn apply(&mut self, model: &mut M) -> Result<()> {
        for index in 0..self.children.len() {
            if let Err(error) = self.children[index].apply(model) {
                for done in (0..index).rev() {
                    let _ = self.children[done].revert(model);
                }
                return Err(error);
            }
        }
        Ok(())
    }

    fn revert(&mut self, model: &mut M) -> Result<()> {
        for index in (0..self.children.len()).rev() {
            self.children[index].revert(model)?;
        }
        Ok(())
    }
}

pub struct SnapshotEdit<M> {
    label: String,
    after: M,
    before: Option<M>,
}

impl<M> SnapshotEdit<M> {
    pub fn new(label: impl Into<String>, after: M) -> Self {
        Self {
            label: label.into(),
            after,
            before: None,
        }
    }
}

impl<M: Clone + Send> Edit<M> for SnapshotEdit<M> {
    fn label(&self) -> String {
        self.label.clone()
    }

    fn apply(&mut self, model: &mut M) -> Result<()> {
        self.before = Some(std::mem::replace(model, self.after.clone()));
        Ok(())
    }

    fn revert(&mut self, model: &mut M) -> Result<()> {
        let before = self
            .before
            .take()
            .ok_or_else(|| AppError::Internal("edit was never applied".into()))?;
        *model = before;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HistoryState {
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_label: Option<String>,
    pub redo_label: Option<String>,
    pub dirty: bool,
}

pub struct History<M> {
    undo: Vec<Box<dyn Edit<M>>>,
    redo: Vec<Box<dyn Edit<M>>>,
    clean_at: Option<usize>,
    limit: usize,
}

impl<M> History<M> {
    pub fn new(limit: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            clean_at: Some(0),
            limit: limit.max(1),
        }
    }

    pub fn execute(&mut self, mut edit: Box<dyn Edit<M>>, model: &mut M) -> Result<()> {
        edit.apply(model)?;
        self.redo.clear();
        if self.clean_at.is_some_and(|clean| clean > self.undo.len()) {
            self.clean_at = None;
        }
        self.undo.push(edit);
        if self.undo.len() > self.limit {
            self.undo.remove(0);
            self.clean_at = self.clean_at.and_then(|clean| clean.checked_sub(1));
        }
        Ok(())
    }

    pub fn undo(&mut self, model: &mut M) -> Result<()> {
        let mut edit = self.undo.pop().ok_or(AppError::NothingTo("undo"))?;
        match edit.revert(model) {
            Ok(()) => {
                self.redo.push(edit);
                Ok(())
            }
            Err(error) => {
                self.undo.push(edit);
                Err(error)
            }
        }
    }

    pub fn redo(&mut self, model: &mut M) -> Result<()> {
        let mut edit = self.redo.pop().ok_or(AppError::NothingTo("redo"))?;
        match edit.apply(model) {
            Ok(()) => {
                self.undo.push(edit);
                Ok(())
            }
            Err(error) => {
                self.redo.push(edit);
                Err(error)
            }
        }
    }

    pub fn mark_clean(&mut self) {
        self.clean_at = Some(self.undo.len());
    }

    pub fn is_dirty(&self) -> bool {
        self.clean_at != Some(self.undo.len())
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.clean_at = Some(0);
    }

    pub fn state(&self) -> HistoryState {
        HistoryState {
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
            undo_label: self.undo.last().map(|edit| edit.label()),
            redo_label: self.redo.last().map(|edit| edit.label()),
            dirty: self.is_dirty(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Push(i32);
    impl Edit<Vec<i32>> for Push {
        fn label(&self) -> String {
            format!("push {}", self.0)
        }
        fn apply(&mut self, model: &mut Vec<i32>) -> Result<()> {
            model.push(self.0);
            Ok(())
        }
        fn revert(&mut self, model: &mut Vec<i32>) -> Result<()> {
            model.pop();
            Ok(())
        }
    }

    struct Failing;
    impl Edit<Vec<i32>> for Failing {
        fn label(&self) -> String {
            "failing".into()
        }
        fn apply(&mut self, _: &mut Vec<i32>) -> Result<()> {
            Err(AppError::InvalidInput("boom".into()))
        }
        fn revert(&mut self, _: &mut Vec<i32>) -> Result<()> {
            Ok(())
        }
    }

    fn history() -> (History<Vec<i32>>, Vec<i32>) {
        (History::new(100), Vec::new())
    }

    #[test]
    fn undo_and_redo_restore_model_state() {
        let (mut h, mut m) = history();
        h.execute(Box::new(Push(1)), &mut m).unwrap();
        h.execute(Box::new(Push(2)), &mut m).unwrap();
        assert_eq!(m, [1, 2]);
        h.undo(&mut m).unwrap();
        assert_eq!(m, [1]);
        h.redo(&mut m).unwrap();
        assert_eq!(m, [1, 2]);
        assert_eq!(h.state().undo_label.as_deref(), Some("push 2"));
    }

    #[test]
    fn snapshot_edit_swaps_whole_models_in_both_directions() {
        let (mut h, mut m) = history();
        m.push(1);
        h.execute(Box::new(SnapshotEdit::new("replace", vec![7, 8])), &mut m)
            .unwrap();
        assert_eq!(m, [7, 8]);
        h.undo(&mut m).unwrap();
        assert_eq!(m, [1]);
        h.redo(&mut m).unwrap();
        assert_eq!(m, [7, 8]);
    }

    #[test]
    fn empty_stacks_report_nothing_to_do() {
        let (mut h, mut m) = history();
        assert!(matches!(h.undo(&mut m), Err(AppError::NothingTo("undo"))));
        assert!(matches!(h.redo(&mut m), Err(AppError::NothingTo("redo"))));
    }

    #[test]
    fn new_edit_discards_redo_branch() {
        let (mut h, mut m) = history();
        h.execute(Box::new(Push(1)), &mut m).unwrap();
        h.undo(&mut m).unwrap();
        h.execute(Box::new(Push(9)), &mut m).unwrap();
        assert!(!h.state().can_redo);
        assert_eq!(m, [9]);
    }

    #[test]
    fn failed_edit_leaves_history_and_model_unchanged() {
        let (mut h, mut m) = history();
        h.execute(Box::new(Push(1)), &mut m).unwrap();
        assert!(h.execute(Box::new(Failing), &mut m).is_err());
        assert_eq!(m, [1]);
        assert_eq!(h.state().undo_label.as_deref(), Some("push 1"));
    }

    #[test]
    fn dirty_flag_follows_the_saved_point() {
        let (mut h, mut m) = history();
        assert!(!h.is_dirty());
        h.execute(Box::new(Push(1)), &mut m).unwrap();
        assert!(h.is_dirty());
        h.mark_clean();
        assert!(!h.is_dirty());
        h.execute(Box::new(Push(2)), &mut m).unwrap();
        assert!(h.is_dirty());
        h.undo(&mut m).unwrap();
        assert!(!h.is_dirty());
        h.undo(&mut m).unwrap();
        assert!(h.is_dirty());
    }

    #[test]
    fn saved_point_is_lost_when_its_branch_is_discarded() {
        let (mut h, mut m) = history();
        h.execute(Box::new(Push(1)), &mut m).unwrap();
        h.execute(Box::new(Push(2)), &mut m).unwrap();
        h.mark_clean();
        h.undo(&mut m).unwrap();
        h.undo(&mut m).unwrap();
        h.execute(Box::new(Push(7)), &mut m).unwrap();
        assert!(h.is_dirty());
        h.undo(&mut m).unwrap();
        assert!(h.is_dirty());
    }

    #[test]
    fn limit_drops_oldest_and_tracks_saved_point() {
        let mut h = History::new(2);
        let mut m = Vec::new();
        h.execute(Box::new(Push(1)), &mut m).unwrap();
        h.mark_clean();
        h.execute(Box::new(Push(2)), &mut m).unwrap();
        h.execute(Box::new(Push(3)), &mut m).unwrap();
        h.execute(Box::new(Push(4)), &mut m).unwrap();
        assert_eq!(m, [1, 2, 3, 4]);
        h.undo(&mut m).unwrap();
        h.undo(&mut m).unwrap();
        assert!(matches!(h.undo(&mut m), Err(AppError::NothingTo("undo"))));
        assert_eq!(m, [1, 2]);
        assert!(h.is_dirty());
    }

    #[test]
    fn composite_applies_atomically_and_rolls_back_on_failure() {
        let (mut h, mut m) = history();
        let ok = CompositeEdit::new("group", vec![Box::new(Push(1)), Box::new(Push(2))]);
        h.execute(Box::new(ok), &mut m).unwrap();
        assert_eq!(m, [1, 2]);
        h.undo(&mut m).unwrap();
        assert!(m.is_empty());
        let bad = CompositeEdit::new("group", vec![Box::new(Push(5)), Box::new(Failing)]);
        assert!(h.execute(Box::new(bad), &mut m).is_err());
        assert!(m.is_empty());
        assert!(!h.state().can_undo);
    }
}
