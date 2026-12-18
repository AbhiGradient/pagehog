mod model;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use model::{DocumentModel, PageRef, PageView, SourceRef};

use crate::engine::DocumentInfo;
use crate::error::{AppError, Result};
use crate::history::{Edit, History, HistoryState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(Uuid);

impl SessionId {
    fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl std::fmt::Display for SessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for SessionId {
    type Err = AppError;

    fn from_str(value: &str) -> Result<Self> {
        Uuid::parse_str(value)
            .map(Self)
            .map_err(|_| AppError::InvalidInput("invalid session id".into()))
    }
}

pub struct Session<M> {
    pub id: SessionId,
    pub path: PathBuf,
    pub info: DocumentInfo,
    pub model: M,
    pub history: History<M>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SessionSummary {
    pub id: SessionId,
    pub name: String,
    pub path: String,
    pub page_count: usize,
    pub active: bool,
    pub history: HistoryState,
}

pub struct SessionManager<M> {
    sessions: HashMap<SessionId, Session<M>>,
    order: Vec<SessionId>,
    active: Option<SessionId>,
    history_limit: usize,
}

impl<M> SessionManager<M> {
    pub fn new(history_limit: usize) -> Self {
        Self {
            sessions: HashMap::new(),
            order: Vec::new(),
            active: None,
            history_limit,
        }
    }

    pub fn open(&mut self, path: PathBuf, info: DocumentInfo, model: M) -> SessionId {
        let id = SessionId::new();
        self.sessions.insert(
            id,
            Session {
                id,
                path,
                info,
                model,
                history: History::new(self.history_limit),
            },
        );
        self.order.push(id);
        self.active = Some(id);
        id
    }

    pub fn close(&mut self, id: SessionId, force: bool) -> Result<()> {
        let session = self.sessions.get(&id).ok_or_else(|| not_found(id))?;
        if session.history.is_dirty() && !force {
            return Err(AppError::UnsavedChanges);
        }
        let position = self.order.iter().position(|candidate| *candidate == id);
        self.sessions.remove(&id);
        self.order.retain(|candidate| *candidate != id);
        if self.active == Some(id) {
            self.active = position
                .and_then(|index| self.order.get(index).or_else(|| self.order.last()))
                .copied();
        }
        Ok(())
    }

    pub fn activate(&mut self, id: SessionId) -> Result<()> {
        if !self.sessions.contains_key(&id) {
            return Err(not_found(id));
        }
        self.active = Some(id);
        Ok(())
    }

    pub fn move_session(&mut self, id: SessionId, new_index: usize) -> Result<()> {
        let position = self
            .order
            .iter()
            .position(|candidate| *candidate == id)
            .ok_or_else(|| not_found(id))?;
        let item = self.order.remove(position);
        self.order.insert(new_index.min(self.order.len()), item);
        Ok(())
    }

    pub fn active_id(&self) -> Option<SessionId> {
        self.active
    }

    pub fn find_by_path(&self, path: &Path) -> Vec<SessionId> {
        self.order
            .iter()
            .filter(|id| self.sessions[id].path == path)
            .copied()
            .collect()
    }

    pub fn session(&self, id: SessionId) -> Result<&Session<M>> {
        self.sessions.get(&id).ok_or_else(|| not_found(id))
    }

    pub fn session_mut(&mut self, id: SessionId) -> Result<&mut Session<M>> {
        self.sessions.get_mut(&id).ok_or_else(|| not_found(id))
    }

    pub fn execute(&mut self, id: SessionId, edit: Box<dyn Edit<M>>) -> Result<HistoryState> {
        let session = self.sessions.get_mut(&id).ok_or_else(|| not_found(id))?;
        session.history.execute(edit, &mut session.model)?;
        Ok(session.history.state())
    }

    pub fn undo(&mut self, id: SessionId) -> Result<HistoryState> {
        let session = self.sessions.get_mut(&id).ok_or_else(|| not_found(id))?;
        session.history.undo(&mut session.model)?;
        Ok(session.history.state())
    }

    pub fn redo(&mut self, id: SessionId) -> Result<HistoryState> {
        let session = self.sessions.get_mut(&id).ok_or_else(|| not_found(id))?;
        session.history.redo(&mut session.model)?;
        Ok(session.history.state())
    }

    pub fn mark_saved(&mut self, id: SessionId) -> Result<()> {
        self.sessions
            .get_mut(&id)
            .ok_or_else(|| not_found(id))?
            .history
            .mark_clean();
        Ok(())
    }

    pub fn list(&self) -> Vec<SessionSummary> {
        self.list_with(|_| None)
    }

    pub fn list_with(&self, page_count: impl Fn(&M) -> Option<usize>) -> Vec<SessionSummary> {
        self.order
            .iter()
            .map(|id| {
                let session = &self.sessions[id];
                SessionSummary {
                    id: *id,
                    name: session
                        .path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_else(|| session.path.display().to_string()),
                    path: session.path.display().to_string(),
                    page_count: page_count(&session.model).unwrap_or(session.info.page_count),
                    active: self.active == Some(*id),
                    history: session.history.state(),
                }
            })
            .collect()
    }
}

fn not_found(id: SessionId) -> AppError {
    AppError::NotFound(format!("session {id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Add(i32);
    impl Edit<i32> for Add {
        fn label(&self) -> String {
            format!("add {}", self.0)
        }
        fn apply(&mut self, model: &mut i32) -> Result<()> {
            *model += self.0;
            Ok(())
        }
        fn revert(&mut self, model: &mut i32) -> Result<()> {
            *model -= self.0;
            Ok(())
        }
    }

    fn info(pages: usize) -> DocumentInfo {
        DocumentInfo {
            backend: "test".into(),
            page_count: pages,
            encrypted: false,
            repaired: false,
            pdf_version: "1.7".into(),
            pages: Vec::new(),
        }
    }

    fn manager() -> SessionManager<i32> {
        SessionManager::new(50)
    }

    #[test]
    fn sessions_have_independent_histories() {
        let mut m = manager();
        let a = m.open("a.pdf".into(), info(2), 0);
        let b = m.open("b.pdf".into(), info(3), 0);
        m.execute(a, Box::new(Add(5))).unwrap();
        assert_eq!(m.session(a).unwrap().model, 5);
        assert_eq!(m.session(b).unwrap().model, 0);
        assert!(m.undo(b).is_err());
        m.undo(a).unwrap();
        assert_eq!(m.session(a).unwrap().model, 0);
    }

    #[test]
    fn same_file_can_be_open_in_two_independent_sessions() {
        let mut m = manager();
        let first = m.open("a.pdf".into(), info(1), 0);
        let second = m.open("a.pdf".into(), info(1), 0);
        assert_ne!(first, second);
        assert_eq!(m.find_by_path(Path::new("a.pdf")).len(), 2);
    }

    #[test]
    fn closing_a_dirty_session_requires_force() {
        let mut m = manager();
        let a = m.open("a.pdf".into(), info(1), 0);
        m.execute(a, Box::new(Add(1))).unwrap();
        assert!(matches!(m.close(a, false), Err(AppError::UnsavedChanges)));
        m.mark_saved(a).unwrap();
        m.close(a, false).unwrap();
        assert!(m.list().is_empty());
    }

    #[test]
    fn closing_the_active_session_activates_a_neighbour() {
        let mut m = manager();
        let a = m.open("a.pdf".into(), info(1), 0);
        let b = m.open("b.pdf".into(), info(1), 0);
        let c = m.open("c.pdf".into(), info(1), 0);
        m.activate(b).unwrap();
        m.close(b, false).unwrap();
        assert_eq!(m.active_id(), Some(c));
        m.close(c, false).unwrap();
        assert_eq!(m.active_id(), Some(a));
        m.close(a, false).unwrap();
        assert_eq!(m.active_id(), None);
    }

    #[test]
    fn tabs_can_be_reordered_and_listed_in_order() {
        let mut m = manager();
        let a = m.open("a.pdf".into(), info(1), 0);
        let _b = m.open("b.pdf".into(), info(1), 0);
        let c = m.open("c.pdf".into(), info(1), 0);
        m.move_session(c, 0).unwrap();
        m.move_session(a, 99).unwrap();
        let names: Vec<_> = m.list().into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["c.pdf", "b.pdf", "a.pdf"]);
    }

    #[test]
    fn unknown_session_is_not_found() {
        let mut m = manager();
        let ghost: SessionId = "00000000-0000-4000-8000-000000000000".parse().unwrap();
        assert!(matches!(m.activate(ghost), Err(AppError::NotFound(_))));
        assert!(matches!(m.undo(ghost), Err(AppError::NotFound(_))));
    }
}
