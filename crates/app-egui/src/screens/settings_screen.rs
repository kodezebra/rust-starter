use crate::app::NotesApp;
use shared_ui::components as ui;
use shared_ui::icons::Icon;
use shared_ui::theme::Theme;

impl NotesApp {
    /// Persist appearance/zoom, then repaint next frame (the shell is the
    /// only place allowed to touch global visuals).
    fn appearance_changed(&mut self) {
        self.settings.theme = Some(self.theme.name().to_owned());
        self.settings.zoom = Some(self.settings.zoom());
        self.save_settings();
        self.theme_dirty = true;
    }

    pub fn show_settings(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Settings");
            ui.add_space(4.0);
            ui.label(
                "How this computer looks. Changes take effect immediately and are remembered.",
            );
            ui.add_space(12.0);

            ui::card(ui, |ui| {
                ui.label(ui::semibold("Appearance").size(shared_ui::tokens::TYPE.body));
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    for (theme, icon, label) in [
                        (Theme::Light, Icon::SUN, "Light"),
                        (Theme::Dark, Icon::MOON, "Dark"),
                        (Theme::Contrast, Icon::CONTRAST, "Contrast"),
                    ] {
                        if ui::choice_card(ui, icon, label, self.theme == theme, 130.0).clicked()
                            && self.theme != theme
                        {
                            self.theme = theme;
                            self.appearance_changed();
                        }
                    }
                });
                ui.add_space(12.0);
                ui::field_label(ui, "Display zoom");
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let zoom = self.settings.zoom();
                    if ui::quiet_compact(ui, "Zoom out").clicked() {
                        self.settings.zoom = Some(crate::theme::step_zoom(zoom, false));
                        self.appearance_changed();
                    }
                    if ui::secondary_compact(ui, "Zoom in").clicked() {
                        self.settings.zoom = Some(crate::theme::step_zoom(zoom, true));
                        self.appearance_changed();
                    }
                    if ui::quiet_compact(ui, "Reset").clicked() {
                        self.settings.zoom = Some(crate::theme::DESKTOP_ZOOM);
                        self.appearance_changed();
                    }
                    ui.label(format!("{:.0}%", zoom * 100.0));
                });
                ui::caption(
                    ui,
                    "Smaller zoom fits more on screen; larger is easier to read.",
                );
            });
        });
    }
}
