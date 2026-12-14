//! EXAMPLE service — business rules live here, never in HTTP handlers
//! or egui screens. Replace with your product's services.

use crate::db::notes_repo;
use crate::domain::notes::{Note, NoteInput};
use crate::error::{AppError, Result};
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
pub struct NotesService {
    db: Arc<Mutex<Connection>>,
}

impl NotesService {
    pub fn new(db: Arc<Mutex<Connection>>) -> Self {
        Self { db }
    }

    pub fn create(&self, input: NoteInput, idempotency_key: Option<&str>) -> Result<Note> {
        let db = self.db.lock().expect("db lock poisoned");
        if let Some(key) = idempotency_key.filter(|k| !k.trim().is_empty()) {
            if let Some(existing_id) = notes_repo::find_idempotency(&db, key)? {
                return notes_repo::require_note(&db, existing_id);
            }
        }
        let note = Note::new(&input)?;
        notes_repo::insert(&db, &note)?;
        if let Some(key) = idempotency_key.filter(|k| !k.trim().is_empty()) {
            notes_repo::store_idempotency(&db, key, note.id)?;
        }
        Ok(note)
    }

    pub fn list(&self, search: Option<&str>) -> Result<Vec<Note>> {
        let db = self.db.lock().expect("db lock poisoned");
        notes_repo::list(&db, search)
    }

    pub fn get(&self, id: Uuid) -> Result<Note> {
        let db = self.db.lock().expect("db lock poisoned");
        notes_repo::require_note(&db, id)
    }

    pub fn update(&self, id: Uuid, input: NoteInput) -> Result<Note> {
        let db = self.db.lock().expect("db lock poisoned");
        let mut note = notes_repo::require_note(&db, id)?;
        note.apply_edit(&input)?;
        notes_repo::update(&db, &note)?;
        Ok(note)
    }

    pub fn delete(&self, id: Uuid) -> Result<()> {
        let db = self.db.lock().expect("db lock poisoned");
        if notes_repo::delete(&db, id)? {
            Ok(())
        } else {
            Err(AppError::not_found("note not found"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn service() -> NotesService {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        db::init_schema(&conn).unwrap();
        NotesService::new(Arc::new(Mutex::new(conn)))
    }

    fn input(title: &str, body: &str) -> NoteInput {
        NoteInput {
            title: title.into(),
            body: body.into(),
        }
    }

    #[test]
    fn create_list_search_update_delete() {
        let svc = service();
        let a = svc.create(input("Shopping", "milk"), None).unwrap();
        svc.create(input("Ideas", "build a starter"), None).unwrap();
        assert_eq!(svc.list(None).unwrap().len(), 2);
        let found = svc.list(Some("shop")).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, a.id);
        let edited = svc
            .update(a.id, input("Shopping done", "milk and eggs"))
            .unwrap();
        assert_eq!(edited.title, "Shopping done");
        svc.delete(a.id).unwrap();
        assert!(svc.get(a.id).is_err());
        assert_eq!(svc.list(None).unwrap().len(), 1);
    }

    #[test]
    fn idempotent_create_returns_same_note() {
        let svc = service();
        let first = svc.create(input("Once", "only"), Some("key-1")).unwrap();
        let second = svc.create(input("Once", "only"), Some("key-1")).unwrap();
        assert_eq!(first.id, second.id);
        assert_eq!(svc.list(None).unwrap().len(), 1);
    }

    #[test]
    fn validation_and_not_found() {
        let svc = service();
        assert!(svc.create(input("   ", "x"), None).is_err());
        assert!(svc.get(Uuid::new_v4()).is_err());
    }
}
