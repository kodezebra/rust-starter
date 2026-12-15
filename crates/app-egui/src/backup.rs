//! Data safety actions for the Settings screen: notes JSON export/import
//! (works in every role, through the existing adapter) and a consistent
//! database snapshot for computers that own the data (host/standalone).
//!
//! Deliberately file-based, no file dialog dependency: exports and backups
//! land in `<data-dir>/exports` and `<data-dir>/backups`, and import reads
//! `<data-dir>/exports/notes-import.json`. The Settings screen shows the
//! exact paths, so nothing is hidden in a dialog the user can't find again.

use crate::adapter::NotesAdapter;
use app_core::domain::notes::{Note, NoteInput};
use std::path::{Path, PathBuf};
use tokio::runtime::Runtime;
use uuid::Uuid;

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}

/// Write notes as a pretty JSON array. The shape is the `Note` struct;
/// import reads `title`/`body` and ignores the rest (fresh ids/times).
pub fn write_notes_export(notes: &[Note], path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(notes).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// Read an export file back as note inputs (extra fields ignored).
pub fn read_notes_import(path: &Path) -> Result<Vec<NoteInput>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// Export every note (through whichever transport is live) to a
/// timestamped JSON file under `<data-dir>/exports`.
pub fn export_notes(
    adapter: &NotesAdapter,
    rt: &Runtime,
    data_dir: &Path,
) -> Result<PathBuf, String> {
    let notes = adapter.list(rt, None)?;
    let path = data_dir
        .join("exports")
        .join(format!("notes-export-{}.json", stamp()));
    write_notes_export(&notes, &path)?;
    Ok(path)
}

/// Import notes from `<data-dir>/exports/notes-import.json`, creating each
/// as a new note (fresh id/timestamps). Returns `(imported, failed)`.
pub fn import_notes(
    adapter: &NotesAdapter,
    rt: &Runtime,
    data_dir: &Path,
) -> Result<(usize, usize), String> {
    let path = data_dir.join("exports").join("notes-import.json");
    let inputs = read_notes_import(&path)?;
    let (mut ok, mut failed) = (0usize, 0usize);
    for input in inputs {
        let key = Uuid::new_v4().to_string();
        match adapter.create(rt, input, &key) {
            Ok(_) => ok += 1,
            Err(_) => failed += 1,
        }
    }
    Ok((ok, failed))
}

/// A consistent snapshot of the product database via SQLite `VACUUM INTO`
/// (safe while the host server has the database open in WAL mode: the
/// snapshot is taken in a read transaction on its own connection).
pub fn backup_database_file(db_path: &Path, data_dir: &Path) -> Result<PathBuf, String> {
    let dir = data_dir.join("backups");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("notes-backup-{}.db", stamp()));
    let conn = rusqlite::Connection::open(db_path).map_err(|e| e.to_string())?;
    // VACUUM INTO takes a string literal, not a bound parameter.
    let sql = format!(
        "VACUUM INTO '{}'",
        path.display().to_string().replace('\'', "''")
    );
    conn.execute_batch(&sql).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("notes-backup-{tag}-{}", Uuid::new_v4()))
    }

    #[test]
    fn export_import_roundtrip_preserves_titles_and_bodies() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("exports").join("notes.json");
        let notes = vec![
            Note::new(&NoteInput {
                title: "Shopping".into(),
                body: "milk".into(),
            })
            .unwrap(),
            Note::new(&NoteInput {
                title: "Ideas".into(),
                body: String::new(),
            })
            .unwrap(),
        ];
        write_notes_export(&notes, &path).unwrap();
        let inputs = read_notes_import(&path).unwrap();
        assert_eq!(inputs.len(), 2);
        assert_eq!(inputs[0].title, "Shopping");
        assert_eq!(inputs[0].body, "milk");
        assert_eq!(inputs[1].title, "Ideas");
    }

    #[test]
    fn database_backup_is_a_consistent_copy() {
        let dir = temp_dir("db");
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("notes.db");
        {
            let conn = rusqlite::Connection::open(&db_path).unwrap();
            conn.execute_batch(
                "CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT); INSERT INTO notes (title) VALUES ('hello');",
            )
            .unwrap();
        }
        let backup = backup_database_file(&db_path, &dir).unwrap();
        assert!(backup.exists());
        let conn = rusqlite::Connection::open(&backup).unwrap();
        let title: String = conn
            .query_row("SELECT title FROM notes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(title, "hello");
    }
}
