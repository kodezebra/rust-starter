use crate::app::NotesApp;

impl NotesApp {
    /// Developer-only (`--showcase`): delegates to the shared-ui showcase.
    /// Startup/picker/host-client flow above this screen is untouched.
    pub fn show_showcase(&mut self, ui: &mut egui::Ui) {
        self.showcase_ui.show(ui);
    }
}
