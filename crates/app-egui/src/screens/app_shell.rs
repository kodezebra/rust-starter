use crate::app::{NotesApp, Phase, Screen};
use egui::RichText;
use shared_ui::icons::Icon;
use shared_ui::shell::{self, Sidebar};
use shared_ui::theme;
use shared_ui::tokens::{SPACING, TYPE};

impl NotesApp {
    fn role_badge(&self) -> &'static str {
        match self.phase {
            Phase::Picker => "[Setup]",
            Phase::Running if self.is_standalone => "[Standalone]",
            Phase::Running if self.is_host => "[Host]",
            Phase::Running => "[Client]",
        }
    }

    fn screen_title(&self) -> &'static str {
        match self.screen {
            Screen::Notes => "Notes",
            Screen::Network => "Network",
            Screen::Settings => "Settings",
        }
    }

    /// Running chrome from shared-ui regions (status → sidebar → topbar →
    /// banner → workspace), the same order the showcase uses. Panels are
    /// claimed in call order from the root `Ui` (egui 0.36).
    pub(crate) fn show_shell(&mut self, ui: &mut egui::Ui) {
        let palette = theme::current(ui.ctx());

        shell::status(ui, |ui| {
            ui.label(
                RichText::new(&self.status)
                    .size(TYPE.status)
                    .color(palette.text_muted),
            );
            shell::status_end(ui, |ui| {
                shell::status_item(ui, Icon::USER, &self.device_name, palette.text_muted.into());
            });
        });

        // Local copy first: the closure needs `self` while the panel needs
        // `&mut open` (POS pattern); commit after the panel draws.
        let mut sidebar_open = self.sidebar_open;
        shell::sidebar(ui, Sidebar::default(), &mut sidebar_open, |ui| {
            ui.vertical(|ui| {
                ui.add_space(SPACING.xs);
                ui.label(shared_ui::components::semibold(&self.config.lan.display_name).size(19.0));
                ui.add_space(SPACING.xxs);
                ui.label(
                    RichText::new(format!(
                        "{}  v{}",
                        self.role_badge(),
                        env!("CARGO_PKG_VERSION")
                    ))
                    .size(TYPE.small)
                    .color(palette.text_muted),
                );
                ui.add_space(SPACING.xl);
                ui.label(
                    RichText::new("WORKSPACE")
                        .size(10.0)
                        .color(palette.text_muted)
                        .strong(),
                );
                ui.add_space(SPACING.sm);
                if shell::nav_item_icon(ui, self.screen == Screen::Notes, Icon::NOTE, "Notes")
                    .clicked()
                {
                    self.screen = Screen::Notes;
                }
                if shell::nav_item_icon(
                    ui,
                    self.screen == Screen::Network,
                    Icon::NETWORK,
                    "Network",
                )
                .clicked()
                {
                    self.screen = Screen::Network;
                }
                if shell::nav_item_icon(
                    ui,
                    self.screen == Screen::Settings,
                    Icon::SETTINGS,
                    "Settings",
                )
                .clicked()
                {
                    self.screen = Screen::Settings;
                }
                let spare = (ui.available_height() - 20.0).max(8.0);
                ui.add_space(spare);
                shared_ui::components::caption(ui, &self.device_name);
            });
        });
        self.sidebar_open = sidebar_open;

        egui::Panel::top("app_topbar")
            .exact_size(56.0)
            .frame(
                egui::Frame::new()
                    .fill(palette.surface.into())
                    .stroke(egui::Stroke::new(1.0, palette.border))
                    .inner_margin(egui::Margin::symmetric(SPACING.lg as i8, SPACING.sm as i8)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(SPACING.xs);
                    ui.label(
                        shared_ui::components::semibold(self.screen_title())
                            .size(TYPE.heading)
                            .color(palette.text),
                    );
                });
            });

        self.show_banner(ui);

        shell::workspace(ui, |ui| match self.screen {
            Screen::Notes if self.editor.is_some() => self.show_editor(ui),
            Screen::Notes => self.show_notes(ui),
            Screen::Network => self.show_network(ui),
            Screen::Settings => self.show_settings(ui),
        });
    }
}
