use crate::adapter::NotesAdapter;
use crate::screens::note_editor::EditorState;
use crate::settings::{Role, Settings};
use crate::startup::ConnectOutcome;
use app_core::domain::notes::Note;
use app_core::{AppState, ProductConfig};
use lan_net::discovery::{Advertiser, DiscoveredHost};
use lan_net::pairing::{PairStartInfo, PairingService};
use lan_net::store::default_token_store;
use lan_net::{ConnectionState, TokenStore};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// No saved role yet: show the first-run picker.
    Picker,
    /// Role chosen (or forced by CLI): run the app.
    Running,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Notes,
    Network,
}

pub struct NotesApp {
    pub(crate) rt: Runtime,
    pub(crate) config: ProductConfig,
    pub(crate) data_dir: PathBuf,
    pub(crate) persist_settings: bool,
    pub(crate) settings: Settings,
    pub(crate) phase: Phase,
    pub(crate) is_host: bool,
    pub(crate) is_standalone: bool,
    pub(crate) device_id: String,
    pub(crate) device_name: String,
    pub(crate) token_store: Arc<dyn TokenStore>,
    pub(crate) local_state: Option<AppState>,
    pub(crate) pairing: Option<Arc<PairingService>>,
    pub(crate) host_db: Option<Arc<Mutex<Connection>>>,
    /// Kept alive while this host advertises on mDNS.
    pub(crate) _advertiser: Option<Advertiser>,
    pub(crate) server_handle: Option<JoinHandle<()>>,
    pub(crate) adapter: Option<NotesAdapter>,
    pub(crate) connection: ConnectionState,
    pub(crate) screen: Screen,
    pub(crate) status: String,
    pub(crate) notes: Vec<Note>,
    pub(crate) search: String,
    pub(crate) needs_refresh: bool,
    pub(crate) editor: Option<EditorState>,
    pub(crate) delete_confirm: Option<Uuid>,
    pub(crate) hosts: Vec<DiscoveredHost>,
    pub(crate) searching: bool,
    pub(crate) search_rx: Option<mpsc::Receiver<Vec<DiscoveredHost>>>,
    pub(crate) manual_url: String,
    pub(crate) selected_base_url: String,
    pub(crate) pair_code: String,
    pub(crate) host_pairing: Option<PairStartInfo>,
    pub(crate) connect_started: bool,
    pub(crate) connect_rx: Option<mpsc::Receiver<ConnectOutcome>>,
    pub(crate) firewall_rx: Option<mpsc::Receiver<crate::firewall_fix::ProbeOutcome>>,
    pub(crate) firewall_busy: bool,
    pub(crate) firewall_probe_started: bool,
    pub(crate) firewall_probe: Option<crate::firewall_fix::Probe>,
    pub(crate) firewall_error: Option<String>,
}

impl NotesApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rt: Runtime,
        config: ProductConfig,
        data_dir: PathBuf,
        mut settings: Settings,
        persist_settings: bool,
        initial_role: Option<Role>,
        initial_url: String,
        label: String,
    ) -> anyhow::Result<Self> {
        if let Some(role) = initial_role {
            settings.role = Some(role);
        }
        let phase = if initial_role.is_some() {
            Phase::Running
        } else {
            Phase::Picker
        };
        let (connection, status) = match initial_role {
            Some(Role::Client) if initial_url.is_empty() => (
                ConnectionState::disconnected("no host selected"),
                "Choose a host computer in Network to begin.".to_string(),
            ),
            Some(Role::Client) => (
                ConnectionState::Discovered {
                    base_url: initial_url.clone(),
                    host_name: "saved host".into(),
                },
                "Connecting to the saved host…".to_string(),
            ),
            _ => (
                ConnectionState::disconnected("not set up yet"),
                "Welcome — choose how to use this computer.".to_string(),
            ),
        };
        let selected_base_url = if initial_role == Some(Role::Client) {
            initial_url.clone()
        } else {
            String::new()
        };
        let token_store = default_token_store(&config.lan.app_id, &data_dir);
        let device_id = device_id_for(&data_dir);
        let mut app = Self {
            rt,
            config,
            data_dir,
            persist_settings,
            settings,
            phase,
            is_host: false,
            is_standalone: false,
            device_id,
            device_name: label,
            token_store,
            local_state: None,
            pairing: None,
            host_db: None,
            _advertiser: None,
            server_handle: None,
            adapter: None,
            connection,
            screen: Screen::Notes,
            status,
            notes: Vec::new(),
            search: String::new(),
            needs_refresh: false,
            editor: None,
            delete_confirm: None,
            hosts: Vec::new(),
            searching: false,
            search_rx: None,
            manual_url: initial_url,
            selected_base_url,
            pair_code: String::new(),
            host_pairing: None,
            connect_started: false,
            connect_rx: None,
            firewall_rx: None,
            firewall_busy: false,
            firewall_probe_started: false,
            firewall_probe: None,
            firewall_error: None,
        };
        // A known role must be fully started before the window opens,
        // so bind/startup failures get a dialog instead of a flash-close.
        match initial_role {
            Some(Role::Host) => {
                app.enter_host().map_err(|e| anyhow::anyhow!("{e}"))?;
                app.status = "Host ready. Open Network to pair another computer.".into();
            }
            Some(Role::Standalone) => {
                app.enter_standalone().map_err(|e| anyhow::anyhow!("{e}"))?;
                app.status = "Standalone — your notes are only on this computer.".into();
            }
            Some(Role::Client) => app.attempt_saved_connection(),
            None => {}
        }
        Ok(app)
    }

    pub fn load_notes(&mut self) {
        let Some(adapter) = self.adapter.as_ref() else {
            return;
        };
        let search = self.search.clone();
        match adapter.list(&self.rt, Some(&search)) {
            Ok(notes) => {
                self.notes = notes;
                self.needs_refresh = false;
            }
            Err(message) => {
                self.needs_refresh = false;
                self.status = format!("Could not load notes: {message}");
                if message.to_lowercase().contains("unauthorized") {
                    self.connection = ConnectionState::disconnected("pairing rejected by host");
                    self.adapter = None;
                }
            }
        }
    }

    fn role_badge(&self) -> &'static str {
        match self.phase {
            Phase::Picker => "[Setup]",
            Phase::Running if self.is_standalone => "[Standalone]",
            Phase::Running if self.is_host => "[Host]",
            Phase::Running => "[Client]",
        }
    }

    fn show_tabs(&mut self, ui: &mut egui::Ui) {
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

impl eframe::App for NotesApp {
    // egui 0.36 hands the app a root `Ui`; panels nest inside it
    // top, bottom, then central (the stride ui-shell pattern).
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_discovery();
        self.poll_connect_outcome();
        self.poll_firewall();
        if self.needs_refresh {
            self.load_notes();
        }
        if self.phase == Phase::Running {
            egui::Panel::top("top_bar").show(ui, |ui| {
                self.show_tabs(ui);
            });
        }
        egui::Panel::bottom("status_bar").show(ui, |ui| {
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ui, |ui| match self.phase {
            Phase::Picker => self.show_picker(ui),
            Phase::Running if self.screen == Screen::Notes && self.editor.is_some() => {
                self.show_editor(ui)
            }
            Phase::Running => match self.screen {
                Screen::Notes => self.show_notes(ui),
                Screen::Network => self.show_network(ui),
            },
        });
        if self.searching || self.connect_rx.is_some() || self.firewall_busy {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}

fn device_id_for(data_dir: &Path) -> String {
    let path = data_dir.join("device_id.txt");
    if let Ok(text) = std::fs::read_to_string(&path) {
        let trimmed = text.trim();
        if Uuid::parse_str(trimmed).is_ok() {
            return trimmed.to_string();
        }
    }
    let id = Uuid::new_v4().to_string();
    if std::fs::create_dir_all(data_dir).is_ok() {
        let _ = std::fs::write(&path, format!("{id}\n"));
    }
    id
}
