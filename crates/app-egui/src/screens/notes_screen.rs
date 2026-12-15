use crate::app::{NotesApp, Screen};
use crate::components::empty_hint;
use crate::screens::note_editor::EditorState;
use uuid::Uuid;

impl NotesApp {
    pub fn show_notes(&mut self, ui: &mut egui::Ui) {
        if self.adapter.is_none() {
            ui.heading("Not connected");
            ui.label("Choose the host computer to start pairing.");
            if shared_ui::components::primary_button(ui, "Open Network").clicked() {
                self.screen = Screen::Network;
            }
            return;
        }

        let mut refresh = false;
        ui.horizontal(|ui| {
            let response = shared_ui::components::text_field(
                ui,
                &mut self.search,
                "Search title or body…",
                280.0,
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                refresh = true;
            }
            if shared_ui::components::secondary_button(ui, "Search").clicked()
                || shared_ui::components::quiet_button(ui, "Refresh").clicked()
            {
                refresh = true;
            }
            if shared_ui::components::primary_button(ui, "New note").clicked() {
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
                if shared_ui::components::destructive_compact(ui, "Yes, delete").clicked() {
                    self.delete_note(id);
                }
                if shared_ui::components::quiet_compact(ui, "Cancel").clicked() {
                    self.delete_confirm = None;
                }
            });
        } else {
            ui.horizontal(|ui| {
                if shared_ui::components::secondary_compact(ui, "Edit").clicked() {
                    if let Some(note) = self.notes.iter().find(|n| n.id == id).cloned() {
                        self.editor = Some(EditorState::from_note(&note));
                        self.delete_confirm = None;
                    }
                }
                if shared_ui::components::danger_compact(ui, "Delete").clicked() {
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
