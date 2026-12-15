#[cfg(windows)]
use crate::app::NotesApp;
#[cfg(windows)]
use crate::firewall_fix::fallback_command;

#[cfg(windows)]
impl NotesApp {
    pub(crate) fn show_windows_network_section(&mut self, ui: &mut egui::Ui) {
        self.ensure_firewall_probe();
        ui.separator();
        ui.heading("Windows network");
        match &self.firewall_probe {
            None => {
                ui.label("Checking network profile and firewall rules…");
            }
            Some(probe) => {
                match &probe.profile {
                    Some(profile) if profile.category == "Private" => {
                        ui.label(format!(
                            "Network profile: Private ({}) — good.",
                            profile.alias
                        ));
                    }
                    Some(profile) => {
                        ui.label(format!(
                            "Network profile: {} ({}) — Private-scoped firewall rules do not apply here.",
                            profile.category, profile.alias
                        ));
                    }
                    None => {
                        ui.label("Network profile: could not be detected.");
                    }
                }
                if probe.rules_ok {
                    ui.label("Firewall: this app is allowed on Private networks.");
                } else {
                    ui.label("Firewall: this app is not allowed through yet.");
                }
            }
        }
        if self.firewall_busy {
            ui.label("Waiting for the Windows permission prompt…");
        }
        if let Some(error) = &self.firewall_error {
            ui.label(egui::RichText::new(error).color(shared_ui::theme::current(ui.ctx()).danger));
            let exe = std::env::current_exe()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| "<path-to-notes-starter.exe>".into());
            let command = fallback_command(&exe, self.config.lan.port);
            ui.label("Or copy this into an administrator terminal:");
            ui.monospace(&command);
            if shared_ui::components::quiet_compact(ui, "Copy command").clicked() {
                ui.ctx().copy_text(command);
            }
        }
        let needs_private = self
            .firewall_probe
            .as_ref()
            .and_then(|p| p.profile.as_ref())
            .is_some_and(|p| p.category == "Public");
        let needs_rules = self.firewall_probe.as_ref().is_some_and(|p| !p.rules_ok);
        ui.horizontal(|ui| {
            if needs_private || needs_rules {
                let label = match (needs_private, needs_rules) {
                    (true, true) => "Fix network profile and firewall…",
                    (true, false) => "Make this network Private…",
                    (false, true) => "Allow through Windows Firewall…",
                    (false, false) => unreachable!(),
                };
                let fix = ui
                    .scope(|ui| {
                        if self.firewall_busy {
                            ui.disable();
                        }
                        shared_ui::components::primary_button(ui, label)
                    })
                    .inner
                    .clicked();
                if fix {
                    self.start_firewall_fix();
                }
            }
            if needs_private
                && shared_ui::components::quiet_button(ui, "Open network settings").clicked()
            {
                let _ = std::process::Command::new("explorer")
                    .arg("ms-settings:network-wifi")
                    .spawn();
            }
        });
    }
}
