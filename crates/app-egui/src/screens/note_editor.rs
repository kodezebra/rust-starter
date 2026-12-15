use crate::app::NotesApp;
use app_core::domain::notes::{Note, NoteInput};
use uuid::Uuid;

pub struct EditorState {
    pub note_id: Option<Uuid>,
    pub title: String,
    pub body: String,
    pub error: String,
    /// Stable across retries of this form so a double save can't duplicate.
    pub idempotency_key: String,
}

impl EditorState {
    pub fn new() -> Self {
        Self {
            note_id: None,
            title: String::new(),
            body: String::new(),
            error: String::new(),
            idempotency_key: Uuid::new_v4().to_string(),
        }
    }

    pub fn from_note(note: &Note) -> Self {
        Self {
            note_id: Some(note.id),
            title: note.title.clone(),
            body: note.body.clone(),
            error: String::new(),
            idempotency_key: Uuid::new_v4().to_string(),
        }
    }
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

impl NotesApp {
    pub fn show_editor(&mut self, ui: &mut egui::Ui) {
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        ui.heading(if editor.note_id.is_some() {
            "Edit note"
        } else {
            "New note"
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Title");
            ui.add(
                egui::TextEdit::singleline(&mut editor.title)
                    .desired_width(360.0)
                    .hint_text("Note title"),
            );
        });
        ui.add_space(8.0);
        ui.add(
            egui::TextEdit::multiline(&mut editor.body)
                .desired_rows(6)
                .desired_width(f32::INFINITY)
                .hint_text("Write here…"),
        );
        if !editor.error.is_empty() {
            ui.label(
                egui::RichText::new(&editor.error)
                    .color(shared_ui::theme::current(ui.ctx()).danger),
            );
        }
        ui.add_space(12.0);
        let mut save = false;
        let mut cancel = false;
        ui.horizontal(|ui| {
            save = ui.button("Save").clicked();
            cancel = ui.button("Cancel").clicked();
        });
        if cancel {
            self.editor = None;
            return;
        }
        if save {
            self.save_editor();
        }
    }

    fn save_editor(&mut self) {
        let Some(editor) = self.editor.as_ref() else {
            return;
        };
        let input = NoteInput {
            title: editor.title.clone(),
            body: editor.body.clone(),
        };
        let key = editor.idempotency_key.clone();
        let note_id = editor.note_id;
        let Some(adapter) = self.adapter.as_ref() else {
            self.editor.as_mut().expect("editor").error = "Not connected".into();
            return;
        };
        let result = match note_id {
            Some(id) => adapter.update(&self.rt, id, input),
            None => adapter.create(&self.rt, input, &key),
        };
        match result {
            Ok(_) => {
                self.status = "Note saved.".into();
                self.editor = None;
                self.needs_refresh = true;
            }
            Err(message) => {
                self.editor.as_mut().expect("editor").error = message;
            }
        }
    }
}
