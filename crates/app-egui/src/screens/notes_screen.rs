use crate::app::{NotesApp, Screen};
use crate::components::empty_hint;
use crate::screens::note_editor::EditorState;
use uuid::Uuid;

impl NotesApp {
    pub fn show_notes(&mut self, ui: &mut egui::Ui) {
        if self.adapter.is_none() {
            ui.heading("Not connected");
            ui.label("Choose the host computer to start pairing.");
            if ui.button("Open Network").clicked() {
                self.screen = Screen::Network;
            }
            return;
        }

        let mut refresh = false;
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .desired_width(280.0)
                    .hint_text("Search title or body…"),
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                refresh = true;
            }
            if ui.button("Search").clicked() || ui.button("Refresh").clicked() {
                refresh = true;
            }
            if ui.button("New note").clicked() {
                self.editor = Some(EditorState::new());
                self.delete_confirm = None;
            }
        });
        if refresh {
            self.load_notes();
        }

        ui.add_space(8.0);
        if self.notes.is_empty() {
            empty_hint(ui, "No notes found. Create the first one.");
            return;
        }

        let notes = self.notes.clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for note in &notes {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&note.title).strong());
                        ui.label(
                            egui::RichText::new(
                                note.updated_at.format("%Y-%m-%d %H:%M").to_string(),
                            )
                            .small()
                            .color(ui.visuals().weak_text_color()),
                        );
                    });
                    let preview = note
                        .body
                        .lines()
                        .next()
                        .unwrap_or("")
                        .chars()
                        .take(140)
                        .collect::<String>();
                    if !preview.is_empty() {
                        ui.label(preview);
                    }
                    self.note_row_actions(ui, note.id);
                });
                ui.add_space(6.0);
            }
        });
    }

    fn note_row_actions(&mut self, ui: &mut egui::Ui, id: Uuid) {
        if self.delete_confirm == Some(id) {
            ui.horizontal(|ui| {
                ui.label("Delete this note?");
                if ui.button("Yes, delete").clicked() {
                    self.delete_note(id);
                }
                if ui.button("Cancel").clicked() {
                    self.delete_confirm = None;
                }
            });
        } else {
            ui.horizontal(|ui| {
                if ui.button("Edit").clicked() {
                    if let Some(note) = self.notes.iter().find(|n| n.id == id).cloned() {
                        self.editor = Some(EditorState::from_note(&note));
                        self.delete_confirm = None;
                    }
                }
                if ui.button("Delete").clicked() {
                    self.delete_confirm = Some(id);
                }
            });
        }
    }

    fn delete_note(&mut self, id: Uuid) {
        let Some(adapter) = self.adapter.as_ref() else {
            return;
        };
        match adapter.delete(&self.rt, id) {
            Ok(()) => {
                self.status = "Note deleted.".into();
                self.delete_confirm = None;
                self.needs_refresh = true;
            }
            Err(message) => {
                self.status = format!("Delete failed: {message}");
            }
        }
    }
}
