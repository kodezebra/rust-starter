//! EXAMPLE domain — the part a cloned starter replaces first.

use crate::error::{AppError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_BODY_CHARS: usize = 100_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NoteInput {
    pub title: String,
    #[serde(default)]
    pub body: String,
}

pub fn validate(input: &NoteInput) -> Result<(String, String)> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::validation("title is required"));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(AppError::validation(format!(
            "title must be at most {MAX_TITLE_CHARS} characters"
        )));
    }
    if input.body.chars().count() > MAX_BODY_CHARS {
        return Err(AppError::validation(format!(
            "body must be at most {MAX_BODY_CHARS} characters"
        )));
    }
    Ok((title, input.body.clone()))
}

impl Note {
    pub fn new(input: &NoteInput) -> Result<Self> {
        let (title, body) = validate(input)?;
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            title,
            body,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn apply_edit(&mut self, input: &NoteInput) -> Result<()> {
        let (title, body) = validate(input)?;
        self.title = title;
        self.body = body;
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_title() {
        assert!(validate(&NoteInput::default()).is_err());
        let ok = NoteInput {
            title: "  Shopping  ".into(),
            body: String::new(),
        };
        assert_eq!(validate(&ok).unwrap().0, "Shopping");
    }

    #[test]
    fn new_note_trims_title_and_stamps_times() {
        let note = Note::new(&NoteInput {
            title: "Hello".into(),
            body: "world".into(),
        })
        .unwrap();
        assert_eq!(note.title, "Hello");
        assert_eq!(note.created_at, note.updated_at);
    }
}
