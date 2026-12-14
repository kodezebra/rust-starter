//! EXAMPLE repository — replace with your product's entities.

use crate::domain::notes::Note;
use crate::error::{AppError, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

const COLUMNS: &str = "id, title, body, created_at, updated_at";

fn parse_time(text: String) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(&text)
        .map(|t| t.with_timezone(&Utc))
        .unwrap_or_default()
}

fn row_to_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<Note> {
    Ok(Note {
        id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap_or_default(),
        title: row.get(1)?,
        body: row.get(2)?,
        created_at: parse_time(row.get::<_, String>(3)?),
        updated_at: parse_time(row.get::<_, String>(4)?),
    })
}

pub fn insert(conn: &Connection, note: &Note) -> Result<()> {
    conn.execute(
        &format!("INSERT INTO notes ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5)"),
        params![
            note.id.to_string(),
            note.title,
            note.body,
            note.created_at.to_rfc3339(),
            note.updated_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

pub fn get(conn: &Connection, id: Uuid) -> Result<Option<Note>> {
    let note = conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM notes WHERE id = ?1"),
            params![id.to_string()],
            row_to_note,
        )
        .optional()?;
    Ok(note)
}

pub fn list(conn: &Connection, search: Option<&str>) -> Result<Vec<Note>> {
    let (sql, pattern) = match search {
        Some(query) if !query.trim().is_empty() => {
            let escaped = query
                .trim()
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            (
                format!(
                    "SELECT {COLUMNS} FROM notes
                     WHERE title LIKE ?1 ESCAPE '\\' OR body LIKE ?1 ESCAPE '\\'
                     ORDER BY updated_at DESC"
                ),
                Some(format!("%{escaped}%")),
            )
        }
        _ => (
            format!("SELECT {COLUMNS} FROM notes ORDER BY updated_at DESC"),
            None,
        ),
    };
    let mut stmt = conn.prepare(&sql)?;
    let rows = match &pattern {
        Some(p) => stmt.query_map(params![p], row_to_note)?,
        None => stmt.query_map([], row_to_note)?,
    };
    let mut notes = Vec::new();
    for row in rows {
        notes.push(row?);
    }
    Ok(notes)
}

pub fn update(conn: &Connection, note: &Note) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE notes SET title = ?2, body = ?3, updated_at = ?4 WHERE id = ?1",
        params![
            note.id.to_string(),
            note.title,
            note.body,
            note.updated_at.to_rfc3339(),
        ],
    )?;
    Ok(changed > 0)
}

pub fn delete(conn: &Connection, id: Uuid) -> Result<bool> {
    let changed = conn.execute("DELETE FROM notes WHERE id = ?1", params![id.to_string()])?;
    Ok(changed > 0)
}

pub fn find_idempotency(conn: &Connection, key: &str) -> Result<Option<Uuid>> {
    let stored = conn
        .query_row(
            "SELECT note_id FROM idempotency_keys WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    Ok(stored.and_then(|s| Uuid::parse_str(&s).ok()))
}

pub fn store_idempotency(conn: &Connection, key: &str, note_id: Uuid) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO idempotency_keys (key, note_id, created_at) VALUES (?1, ?2, ?3)",
        params![key, note_id.to_string(), Utc::now().to_rfc3339()],
    )?;
    Ok(())
}

pub fn require_note(conn: &Connection, id: Uuid) -> Result<Note> {
    get(conn, id)?.ok_or_else(|| AppError::not_found("note not found"))
}
