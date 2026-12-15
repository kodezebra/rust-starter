use crate::app::{ConfirmAction, NotesApp, Phase, Screen};
use std::time::Instant;

fn format_ago(at: Instant) -> String {
    let secs = at.elapsed().as_secs();
    if secs < 60 {
        format!("{secs}s ago")
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else {
        format!("{}h ago", secs / 3600)
    }
}

impl NotesApp {
    /// Persistent state line under the tabs: hosts always see that
    /// they are sharing (and where); disconnected clients see why
    /// and get a Retry instead of a silent dead list.
    pub(crate) fn show_banner(&mut self, ui: &mut egui::Ui) {
        if self.phase != Phase::Running {
            return;
        }
        if self.is_host {
            let address = format!(
                "{}:{}",
                self.host_lan_ip.as_deref().unwrap_or("this computer"),
                self.host_port.unwrap_or(self.config.lan.port)
            );
            egui::Panel::top("host_banner").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("● Sharing")
                            .color(shared_ui::theme::current(ui.ctx()).success)
                            .strong(),
                    );
                    ui.label(format!("Other computers can connect at {address}"));
                    if ui.small_button("Copy address").clicked() {
                        ui.ctx().copy_text(format!("http://{address}"));
                    }
                });
            });
        } else if !self.is_standalone
            && self.adapter.is_none()
            && self.settings.last_host_id.is_some()
        {
            let last = self
                .last_contact_at
                .map(|at| format!(" Last connected {}.", format_ago(at)))
                .unwrap_or_default();
            egui::Panel::top("host_banner").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "● Can't reach the host computer right now.{last}"
                        ))
                        .color(shared_ui::theme::current(ui.ctx()).warning)
                        .strong(),
                    );
                    if ui.button("Retry").clicked() {
                        self.connect_failures = 0;
                        self.next_connect_retry = None;
                        self.ensure_browsing();
                        self.attempt_saved_connection();
                    }
                });
            });
        }
    }

    /// Confirmation before closing the window or leaving Host role
    /// while sharing — closing silently was the recurring
    /// "Windows can't reach it" trap.
    pub(crate) fn show_confirm_dialog(&mut self, ui: &mut egui::Ui) {
        let Some(action) = self.confirm_action else {
            return;
        };
        let (title, text, stop_label) = match action {
            ConfirmAction::CloseWindow => (
                "Stop sharing?",
                "Other computers are connected to this one. Closing the app will disconnect them.",
                "Stop & close",
            ),
            ConfirmAction::Standalone => (
                "Stop sharing?",
                "Other computers will no longer be able to connect to this one.",
                "Stop sharing",
            ),
            ConfirmAction::Picker => (
                "Stop sharing?",
                "This computer will stop being the host. Other computers will disconnect.",
                "Stop & choose setup",
            ),
        };
        let mut keep = false;
        let mut stop = false;
        egui::Window::new(title)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(text);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Keep sharing").clicked() {
                        keep = true;
                    }
                    if ui.button(stop_label).clicked() {
                        stop = true;
                    }
                });
            });
        if keep {
            self.confirm_action = None;
        }
        if stop {
            self.confirm_action = None;
            match action {
                ConfirmAction::CloseWindow => {
                    self.bypass_close_confirm = true;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ConfirmAction::Standalone => match self.enter_standalone() {
                    Ok(()) => {
                        self.save_settings();
                        self.status = "Standalone again. Sharing stopped.".into();
                    }
                    Err(e) => self.status = e,
                },
                ConfirmAction::Picker => self.back_to_picker(),
            }
        }
    }
}

impl NotesApp {
    fn role_badge(&self) -> &'static str {
        match self.phase {
            Phase::Picker => "[Setup]",
            Phase::Running if self.is_standalone => "[Standalone]",
            Phase::Running if self.is_host => "[Host]",
            Phase::Running => "[Client]",
        }
    }

    pub(crate) fn show_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(&self.config.lan.display_name);
            ui.label(self.role_badge());
            ui.label(
                egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .small()
                    .weak(),
            );
            ui.add_space(16.0);
            if ui
                .selectable_label(self.screen == Screen::Notes, "Notes")
                .clicked()
            {
                self.screen = Screen::Notes;
            }
            if ui
                .selectable_label(self.screen == Screen::Network, "Network")
                .clicked()
            {
                self.screen = Screen::Network;
            }
        });
    }
}
