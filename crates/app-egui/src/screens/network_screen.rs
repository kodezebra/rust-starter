use crate::adapter::NotesAdapter;
use crate::app::{NotesApp, Phase, Screen};
use crate::components::{empty_hint, label_row};
use crate::settings::Role;
use lan_net::discovery::{self, DiscoveredHost};
use lan_net::protocol::PROTOCOL_VERSION;
use lan_net::{ConnectionState, LanClient, NetError};
use std::sync::mpsc;
use std::time::Duration;

impl NotesApp {
    pub fn show_network(&mut self, ui: &mut egui::Ui) {
        self.poll_discovery();
        lan_net::egui_ui::show_status(ui, &self.connection.clone());
        ui.add_space(10.0);
        // Role controls + host/client sections can exceed short
        // windows; keep the pairing controls reachable by scrolling.
        egui::ScrollArea::vertical().show(ui, |ui| {
            self.show_role_section(ui);
            #[cfg(windows)]
            self.show_windows_network_section(ui);
            #[cfg(target_os = "linux")]
            self.show_linux_network_section(ui);
            ui.add_space(12.0);
            if self.is_standalone {
                ui.heading("Standalone");
                ui.label("All data stays on this computer. Nothing is shared over the network — no firewall prompt, no discovery.");
                ui.label("Use “Share with other computers” above if that changes.");
            } else if self.is_host {
                self.show_host_section(ui);
            } else {
                self.show_client_section(ui, true);
            }
        });
    }

    fn show_host_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("Host");
        ui.label("This computer owns the database. Other computers connect to it.");
        ui.add_space(8.0);
        if ui.button("Allow a new computer").clicked() {
            if let Some(pairing) = &self.pairing {
                let info = pairing.start();
                self.status = "Pairing code created. It expires soon.".into();
                self.host_pairing = Some(info);
            }
        }
        if let Some(info) = &self.host_pairing {
            lan_net::egui_ui::pairing_code(ui, &info.code);
            ui.label(format!("Expires at {}", info.expires_at.format("%H:%M:%S")));
        }
        ui.add_space(12.0);
        ui.heading("Paired computers");
        self.show_devices(ui);
    }

    fn show_devices(&mut self, ui: &mut egui::Ui) {
        let Some(db) = self.host_db.clone() else {
            return;
        };
        let devices = {
            let conn = db.lock().expect("db lock poisoned");
            lan_net::registry::list_devices(&conn).unwrap_or_default()
        };
        if devices.is_empty() {
            empty_hint(ui, "No computers paired yet.");
            return;
        }
        for device in devices {
            ui.horizontal(|ui| {
                ui.label(&device.name);
                if device.revoked {
                    ui.label("revoked");
                } else if ui.button("Revoke").clicked() {
                    let conn = db.lock().expect("db lock poisoned");
                    let _ = lan_net::registry::revoke_device(
                        &conn,
                        &device.id,
                        &chrono::Utc::now().to_rfc3339(),
                    );
                    self.status = format!("Revoked {}", device.name);
                }
            });
        }
    }

    pub(crate) fn show_client_section(&mut self, ui: &mut egui::Ui, include_name: bool) {
        ui.heading("Find the host computer");
        ui.label("Discovery needs both computers on the same private LAN. Manual address works when mDNS is unavailable.");
        ui.add_space(8.0);
        if include_name {
            label_row(ui, "This computer's name", &mut self.device_name);
            ui.add_space(8.0);
        }
        if ui.button("Look for computers…").clicked() && !self.searching {
            self.start_discovery();
        }
        if self.searching {
            ui.label("Looking for other computers…");
        }
        if self.hosts.is_empty() && !self.searching {
            empty_hint(ui, "No computers found yet.");
        }
        let hosts = self.hosts.clone();
        for host in &hosts {
            if lan_net::egui_ui::discovered_host_button(ui, host) {
                self.select_host(&host.base_url, &host.host_name);
            }
        }
        ui.add_space(12.0);
        ui.heading("Or enter the host address");
        label_row(ui, "Address", &mut self.manual_url);
        if ui.button("Use this address").clicked() {
            match LanClient::new(self.manual_url.clone()) {
                Ok(client) => {
                    let base = client.base_url().to_string();
                    self.select_host(&base, "entered address");
                }
                Err(e) => self.status = format!("Invalid address: {e}"),
            }
        }
        ui.add_space(12.0);
        ui.heading("Pair");
        ui.label("On the host, choose “Allow a new computer”, then enter its code here once.");
        label_row(ui, "Pairing code", &mut self.pair_code);
        self.pair_code.retain(|c| c.is_ascii_digit());
        if self.pair_code.len() > 6 {
            self.pair_code.truncate(6);
        }
        if ui.button("Connect").clicked() {
            self.connect_to_selected();
        }
    }

    fn select_host(&mut self, base_url: &str, host_name: &str) {
        self.selected_base_url = base_url.to_string();
        self.manual_url = base_url.to_string();
        self.connection = ConnectionState::Discovered {
            base_url: base_url.to_string(),
            host_name: host_name.to_string(),
        };
        self.status =
            format!("Selected {host_name}. Enter the pairing code if needed, then Connect.");
    }

    fn start_discovery(&mut self) {
        let config = self.config.lan.clone();
        let (tx, rx) = mpsc::channel::<Vec<DiscoveredHost>>();
        std::thread::spawn(move || {
            let found = discovery::discover(&config, Duration::from_secs(3)).unwrap_or_default();
            let _ = tx.send(found);
        });
        self.search_rx = Some(rx);
        self.searching = true;
        self.status = "Looking for other computers…".into();
    }

    pub(crate) fn poll_discovery(&mut self) {
        let Some(rx) = &self.search_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(hosts) => {
                self.hosts = hosts;
                self.searching = false;
                self.search_rx = None;
                self.status = format!("Found {} computer(s).", self.hosts.len());
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.searching = false;
                self.search_rx = None;
            }
        }
    }

    fn connect_to_selected(&mut self) {
        if self.selected_base_url.is_empty() {
            self.status = "Find or enter a host address first.".into();
            return;
        }
        let base_url = self.selected_base_url.clone();
        let anonymous = match LanClient::new(base_url.clone()) {
            Ok(client) => client,
            Err(e) => {
                self.status = format!("Invalid address: {e}");
                return;
            }
        };
        let info = match self.rt.block_on(anonymous.health()) {
            Ok(info) => info,
            Err(e) => {
                self.connection = ConnectionState::disconnected("host unreachable");
                self.status = format!("Could not reach host at {base_url}: {e}");
                return;
            }
        };
        if info.protocol_version != PROTOCOL_VERSION {
            self.status = "This host runs an incompatible version. Update both computers.".into();
            return;
        }
        if info.app_id != self.config.lan.app_id {
            self.status = format!(
                "{} is a different application ({}).",
                info.host_name, info.display_name
            );
            return;
        }

        if let Ok(Some(token)) = self.token_store.load(&info.host_id) {
            let candidate = LanClient::new(base_url.clone())
                .expect("valid base url")
                .with_token(token);
            match self.rt.block_on(candidate.health()) {
                Ok(_) => {
                    let own_device_id = self.device_id.clone();
                    self.finish_connect(candidate, &info.host_name, &info.host_id, &own_device_id);
                    return;
                }
                Err(NetError::Unauthorized) => {
                    let _ = self.token_store.delete(&info.host_id);
                    self.status = "Saved pairing was revoked. Pair again with a new code.".into();
                }
                Err(e) => {
                    self.status = format!("Could not connect: {e}");
                    return;
                }
            }
        }

        if self.pair_code.trim().len() != 6 {
            self.status = format!(
                "{} found. Enter the 6-digit code shown on it, then Connect.",
                info.host_name
            );
            self.connection = ConnectionState::Discovered {
                base_url: base_url.clone(),
                host_name: info.host_name.clone(),
            };
            return;
        }
        let device_name = if self.device_name.trim().is_empty() {
            "This PC".to_string()
        } else {
            self.device_name.trim().to_string()
        };
        let code = self.pair_code.trim().to_string();
        let device_id = self.device_id.clone();
        match self
            .rt
            .block_on(anonymous.pair(&code, &device_id, &device_name))
        {
            Ok(pair) => {
                if let Err(e) = self.token_store.save(&info.host_id, &pair.token) {
                    self.status = format!("Paired, but could not save the token on this PC: {e}");
                }
                let paired_device_id = pair.device_id.clone();
                let client = LanClient::new(base_url)
                    .expect("valid base url")
                    .with_token(pair.token);
                self.finish_connect(client, &info.host_name, &info.host_id, &paired_device_id);
            }
            Err(e) => {
                self.status = format!("Pairing failed: {e}");
            }
        }
    }

    pub(crate) fn finish_connect(
        &mut self,
        client: LanClient,
        host_name: &str,
        host_id: &str,
        device_id: &str,
    ) {
        self.adapter = Some(NotesAdapter::Remote(client));
        self.connection = ConnectionState::Connected {
            base_url: self.selected_base_url.clone(),
            host_name: host_name.to_string(),
            device_id: device_id.to_string(),
        };
        self.settings.role = Some(Role::Client);
        self.settings.last_host_id = Some(host_id.to_string());
        if !self.selected_base_url.is_empty() {
            self.settings.last_base_url = Some(self.selected_base_url.clone());
        }
        self.save_settings();
        self.connect_started = true;
        self.phase = Phase::Running;
        self.status = format!("Connected to {host_name}.");
        self.needs_refresh = true;
        self.screen = Screen::Notes;
    }
}
