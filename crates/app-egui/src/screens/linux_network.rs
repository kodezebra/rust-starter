#[cfg(target_os = "linux")]
use crate::app::NotesApp;
#[cfg(target_os = "linux")]
use crate::firewall_fix::linux_fallback_command;

#[cfg(target_os = "linux")]
impl NotesApp {
    pub(crate) fn show_linux_network_section(&mut self, ui: &mut egui::Ui) {
        self.ensure_firewall_probe();
        ui.separator();
        ui.heading("Firewall on this computer");
        match &self.firewall_probe {
            None => {
                ui.label("Checking the firewall…");
            }
            Some(probe) if probe.rules_ok => {
                ui.label("Other computers can connect to this computer. ✓");
            }
            Some(_) => {
                ui.label("Other computers can't reach this computer yet — the firewall is blocking them.");
            }
        }
        if self.firewall_busy {
            ui.label(
                "Waiting for the password prompt — type your password there to allow connections.",
            );
        }
        if let Some(error) = &self.firewall_error {
            ui.label(error.clone());
            let backend = self
                .firewall_probe
                .as_ref()
                .and_then(|p| p.backend.as_deref());
            let command = linux_fallback_command(backend, self.config.lan.port);
            ui.label("Or copy this into a terminal:");
            ui.monospace(&command);
            if shared_ui::components::quiet_compact(ui, "Copy command").clicked() {
                ui.ctx().copy_text(command);
            }
        }
        let blocked = self.firewall_probe.as_ref().is_some_and(|p| !p.rules_ok);
        if blocked {
            ui.label(format!(
                "This asks for your password once and opens only this app's ports ({} and discovery).",
                self.config.lan.port
            ));
            let allow = ui
                .scope(|ui| {
                    if self.firewall_busy {
                        ui.disable();
                    }
                    shared_ui::components::primary_button(ui, "Allow other computers to connect")
                })
                .inner
                .clicked();
            if allow {
                self.start_firewall_fix();
            }
        }
    }
}
