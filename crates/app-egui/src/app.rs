use crate::adapter::NotesAdapter;
use crate::screens::note_editor::EditorState;
use app_core::domain::notes::Note;
use app_core::ProductConfig;
use lan_net::discovery::{Advertiser, DiscoveredHost};
use lan_net::pairing::{PairStartInfo, PairingService};
use lan_net::store::default_token_store;
use lan_net::{ConnectionState, TokenStore};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use tokio::runtime::Runtime;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Notes,
    Network,
}

pub struct NotesApp {
    pub(crate) rt: Runtime,
    pub(crate) config: ProductConfig,
    pub(crate) is_host: bool,
    pub(crate) device_id: String,
    pub(crate) device_name: String,
    pub(crate) token_store: Arc<dyn TokenStore>,
    pub(crate) pairing: Option<Arc<PairingService>>,
    pub(crate) host_db: Option<Arc<Mutex<Connection>>>,
    /// Kept alive for the process lifetime while this host advertises.
    pub(crate) _advertiser: Option<Advertiser>,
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
}

impl NotesApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rt: Runtime,
        config: ProductConfig,
        data_dir: PathBuf,
        is_host: bool,
        host_name: String,
        device_name: String,
        adapter: Option<NotesAdapter>,
        pairing: Option<Arc<PairingService>>,
        host_db: Option<Arc<Mutex<Connection>>>,
        advertiser: Option<Advertiser>,
        initial_url: String,
    ) -> Self {
        let (connection, status) = if is_host {
            (
                ConnectionState::Connected {
                    base_url: format!("http://127.0.0.1:{}", config.lan.port),
                    host_name: host_name.clone(),
                    device_id: "host".into(),
                },
                "Host ready. Open Network to pair another computer.".to_string(),
            )
        } else if initial_url.is_empty() {
            (
                ConnectionState::disconnected("no host selected"),
                "Choose a host computer in Network to begin.".to_string(),
            )
        } else {
            (
                ConnectionState::Discovered {
                    base_url: initial_url.clone(),
                    host_name: "entered address".into(),
                },
                "Host address set. Enter the pairing code if needed, then Connect.".to_string(),
            )
        };
        let selected_base_url = if is_host {
            String::new()
        } else {
            initial_url.clone()
        };
        let token_store = default_token_store(&config.lan.app_id, &data_dir);
        let device_id = device_id_for(&data_dir);
        let needs_refresh = adapter.is_some();
        Self {
            rt,
            config,
            is_host,
            device_id,
            device_name,
            token_store,
            pairing,
            host_db,
            _advertiser: advertiser,
            adapter,
            connection,
            screen: Screen::Notes,
            status,
            notes: Vec::new(),
            search: String::new(),
            needs_refresh,
            editor: None,
            delete_confirm: None,
            hosts: Vec::new(),
            searching: false,
            search_rx: None,
            manual_url: initial_url,
            selected_base_url,
            pair_code: String::new(),
            host_pairing: None,
        }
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

    fn show_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(&self.config.lan.display_name);
            ui.label(if self.is_host { "[Host]" } else { "[Client]" });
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
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.needs_refresh {
            self.load_notes();
        }
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            self.show_tabs(ui);
        });
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.screen == Screen::Notes && self.editor.is_some() {
                self.show_editor(ui);
            } else {
                match self.screen {
                    Screen::Notes => self.show_notes(ui),
                    Screen::Network => self.show_network(ui),
                }
            }
        });
        if self.searching {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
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
