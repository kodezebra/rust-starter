use crate::app::NotesApp;
use crate::components::label_row;

impl NotesApp {
    /// First-run setup: pick this computer's role once. Everything
    /// after this is remembered — daily launches skip this screen.
    pub fn show_picker(&mut self, ui: &mut egui::Ui) {
        // Three setup cards plus the full client section overflow
        // short windows (small screens, OS display scaling) — the
        // pairing code field must always be reachable by scrolling.
        egui::ScrollArea::vertical().show(ui, |ui| {
        ui.heading(&self.config.lan.display_name);
        ui.label(
            egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                .small()
                .weak(),
        );
        ui.label("Welcome. How will this computer be used?");
        ui.add_space(10.0);
        label_row(ui, "Name of this computer", &mut self.device_name);
        ui.add_space(14.0);

        ui.group(|ui| {
            ui.heading("Host computer");
            ui.label(
                "This computer keeps the data and shares it with other computers on the network.",
            );
            if ui.button("Use as host").clicked() {
                self.choose_host();
            }
        });
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.heading("Just me");
            ui.label(
                "Use the app only on this computer. Nothing is shared and no network is needed.",
            );
            if ui.button("Use standalone").clicked() {
                self.choose_standalone();
            }
        });
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.heading("Connect to a host computer");
            ui.label("Another computer is the host. Find it below and pair once — after that this app reconnects by itself.");
            self.show_client_section(ui, false);
        });
        #[cfg(windows)]
        self.show_windows_network_section(ui);
        #[cfg(target_os = "linux")]
        self.show_linux_network_section(ui);
        });
    }

    /// Role controls at the top of the Network screen: switch
    /// sharing on/off, disconnect, or return to the picker.
    pub(crate) fn show_role_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("This computer");
        let role_label = if self.is_standalone {
            "standalone (this computer only)"
        } else if self.is_host {
            "host (sharing with the network)"
        } else {
            "client (connected to a host)"
        };
        ui.label(format!("Currently: {role_label}"));
        ui.horizontal(|ui| {
            if self.is_standalone && ui.button("Share with other computers").clicked() {
                match self.enter_host() {
                    Ok(()) => {
                        self.save_settings();
                        self.status = "Now sharing. Other computers can find this one.".into();
                    }
                    Err(e) => self.status = e,
                }
            }
            if self.is_host && ui.button("Use standalone (stop sharing)").clicked() {
                match self.enter_standalone() {
                    Ok(()) => {
                        self.save_settings();
                        self.status = "Standalone again. Sharing stopped.".into();
                    }
                    Err(e) => self.status = e,
                }
            }
            if !self.is_host
                && !self.is_standalone
                && self.adapter.is_some()
                && ui.button("Disconnect from host").clicked()
            {
                self.disconnect_from_host();
            }
            if ui.button("Choose a different setup…").clicked() {
                self.back_to_picker();
            }
        });
        ui.separator();
    }
}
