use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use crate::error::{AppError, Result};

const MIGRATIONS: &[&str] = &[include_str!("../../migrations/0001_init.sql")];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RecentDocument {
    pub path: String,
    pub last_opened: i64,
    pub page_count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct OperationRecord {
    pub id: i64,
    pub kind: String,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub status: String,
    pub summary: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ClearedHistory {
    pub recent_documents: usize,
    pub operations: usize,
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let _mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        let database = Self {
            conn: Mutex::new(conn),
        };
        database.migrate()?;
        Ok(database)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| AppError::Internal("database lock poisoned".into()))
    }

    fn migrate(&self) -> Result<()> {
        let mut conn = self.lock()?;
        let current: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.execute_batch(&format!("PRAGMA user_version = {};", index + 1))?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn schema_version(&self) -> Result<usize> {
        let version: i64 = self
            .lock()?
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        Ok(version as usize)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.lock()?.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .lock()?
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    pub fn record_recent_document(&self, path: &str, page_count: usize) -> Result<()> {
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM recent_documents WHERE path = ?1", [path])?;
        tx.execute(
            "INSERT INTO recent_documents (path, last_opened, page_count)
             VALUES (?1, strftime('%s','now'), ?2)",
            params![path, page_count as i64],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn list_recent_documents(&self, limit: usize) -> Result<Vec<RecentDocument>> {
        let conn = self.lock()?;
        let mut statement = conn.prepare(
            "SELECT path, last_opened, page_count FROM recent_documents
             ORDER BY last_opened DESC, id DESC LIMIT ?1",
        )?;
        let rows = statement.query_map([limit as i64], |row| {
            Ok(RecentDocument {
                path: row.get(0)?,
                last_opened: row.get(1)?,
                page_count: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn record_operation(&self, kind: &str, status: &str, summary: &str) -> Result<i64> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO operations (kind, started_at, finished_at, status, summary)
             VALUES (?1, strftime('%s','now'), strftime('%s','now'), ?2, ?3)",
            params![kind, status, summary],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_operations(&self, limit: usize) -> Result<Vec<OperationRecord>> {
        let conn = self.lock()?;
        let mut statement = conn.prepare(
            "SELECT id, kind, started_at, finished_at, status, summary FROM operations
             ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = statement.query_map([limit as i64], |row| {
            Ok(OperationRecord {
                id: row.get(0)?,
                kind: row.get(1)?,
                started_at: row.get(2)?,
                finished_at: row.get(3)?,
                status: row.get(4)?,
                summary: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn clear_history(&self) -> Result<ClearedHistory> {
        let conn = self.lock()?;
        let recent_documents = conn.execute("DELETE FROM recent_documents", [])?;
        let operations = conn.execute("DELETE FROM operations", [])?;
        Ok(ClearedHistory {
            recent_documents,
            operations,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_apply_and_are_idempotent_on_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.db");
        let first = Database::open(&path).unwrap();
        assert_eq!(first.schema_version().unwrap(), MIGRATIONS.len());
        first.set_setting("theme", "dark").unwrap();
        drop(first);
        let second = Database::open(&path).unwrap();
        assert_eq!(second.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(
            second.get_setting("theme").unwrap().as_deref(),
            Some("dark")
        );
    }

    #[test]
    fn settings_upsert_and_missing_key() {
        let db = Database::open_in_memory().unwrap();
        assert_eq!(db.get_setting("x").unwrap(), None);
        db.set_setting("x", "1").unwrap();
        db.set_setting("x", "2").unwrap();
        assert_eq!(db.get_setting("x").unwrap().as_deref(), Some("2"));
    }

    #[test]
    fn recent_documents_deduplicate_and_limit() {
        let db = Database::open_in_memory().unwrap();
        db.record_recent_document("a.pdf", 3).unwrap();
        db.record_recent_document("b.pdf", 5).unwrap();
        db.record_recent_document("a.pdf", 4).unwrap();
        let recent = db.list_recent_documents(10).unwrap();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].path, "a.pdf");
        assert_eq!(recent[0].page_count, 4);
        assert_eq!(db.list_recent_documents(1).unwrap().len(), 1);
    }

    #[test]
    fn clearing_history_keeps_settings() {
        let db = Database::open_in_memory().unwrap();
        db.set_setting("theme", "light").unwrap();
        db.record_recent_document("a.pdf", 1).unwrap();
        db.record_operation("merge", "done", "2 files").unwrap();
        let cleared = db.clear_history().unwrap();
        assert_eq!((cleared.recent_documents, cleared.operations), (1, 1));
        assert!(db.list_recent_documents(5).unwrap().is_empty());
        assert!(db.list_operations(5).unwrap().is_empty());
        assert_eq!(db.get_setting("theme").unwrap().as_deref(), Some("light"));
    }
}
