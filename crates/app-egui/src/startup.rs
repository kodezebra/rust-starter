//! Role transitions: picker choices, startup, and role switching.
//! The picker and Network screen call these; they own all the
//! start/stop-server bookkeeping so screens stay declarative.

use crate::adapter::NotesAdapter;
use crate::app::{NotesApp, Phase, Screen};
use crate::settings::Role;
use app_core::api::build_router;
use app_core::AppState;
use lan_net::discovery;
use lan_net::{ConnectionState, LanClient};

pub(crate) struct ConnectOutcome {
    pub client: Option<LanClient>,
    pub host_name: String,
    pub host_id: String,
    pub device_id: String,
    pub error: String,
}

impl NotesApp {
    pub(crate) fn save_settings(&mut self) {
        if !self.persist_settings {
            return;
        }
        if let Err(e) = self.settings.save(&self.data_dir) {
            tracing::warn!("could not save settings: {e}");
        }
    }

    fn local_host_name(&self) -> String {
        let name = self.device_name.trim();
        if name.is_empty() {
            discovery::local_host_name()
        } else {
            name.to_string()
        }
    }

    pub(crate) fn ensure_local_state(&mut self) -> Result<AppState, String> {
        if let Some(state) = &self.local_state {
            return Ok(state.clone());
        }
        let (state, _router) =
            app_core::host::build_host(self.config.clone(), &self.data_dir, self.local_host_name())
                .map_err(|e| e.to_string())?;
        self.local_state = Some(state.clone());
        Ok(state)
    }

    fn stop_server(&mut self) {
        if let Some(handle) = self.server_handle.take() {
            handle.abort();
        }
        if let Some(advertiser) = self._advertiser.take() {
            advertiser.shutdown();
        }
    }

    fn start_server(&mut self, state: AppState) -> Result<(), String> {
        if self.server_handle.is_some() {
            return Ok(());
        }
        let addr = self.config.bind_addr();
        // Bind synchronously: a port clash must surface now (dialog or
        // picker message), not as a silently dead background task.
        let listener = self
            .rt
            .block_on(tokio::net::TcpListener::bind(addr))
            .map_err(|e| {
                format!("Could not start sharing on {addr}: {e}. Is the app already running?")
            })?;
        match discovery::advertise(&self.config.lan, &state.host_id, &state.host_name) {
            Ok(advertiser) => self._advertiser = Some(advertiser),
            Err(e) => {
                tracing::warn!("mDNS unavailable, manual address still works: {e}");
            }
        }
        let router = build_router(state);
        let handle = self.rt.spawn(async move {
            if let Err(e) = lan_net::server::serve_on(listener, router).await {
                tracing::error!("host server stopped: {e}");
            }
        });
        self.server_handle = Some(handle);
        Ok(())
    }

    fn apply_local_state(&mut self, state: &AppState, standalone: bool) {
        self.pairing = Some(state.pairing.clone());
        self.host_db = Some(state.db.clone());
        self.adapter = Some(NotesAdapter::Local(state.service.clone()));
        self.is_host = !standalone;
        self.is_standalone = standalone;
    }

    pub(crate) fn enter_host(&mut self) -> Result<(), String> {
        let state = self.ensure_local_state()?;
        self.start_server(state.clone())?;
        self.apply_local_state(&state, false);
        self.connection = ConnectionState::Connected {
            base_url: format!("http://127.0.0.1:{}", self.config.lan.port),
            host_name: state.host_name.clone(),
            device_id: "host".into(),
        };
        self.settings.role = Some(Role::Host);
        self.settings.host_name = state.host_name.clone();
        self.needs_refresh = true;
        Ok(())
    }

    pub(crate) fn enter_standalone(&mut self) -> Result<(), String> {
        let state = self.ensure_local_state()?;
        self.stop_server();
        self.apply_local_state(&state, true);
        self.connection = ConnectionState::Standalone;
        self.settings.role = Some(Role::Standalone);
        self.settings.host_name = state.host_name.clone();
        self.needs_refresh = true;
        Ok(())
    }

    pub(crate) fn disconnect_from_host(&mut self) {
        if let Some(host_id) = self.settings.last_host_id.clone() {
            let _ = self.token_store.delete(&host_id);
        }
        self.settings.last_host_id = None;
        self.settings.last_base_url = None;
        self.selected_base_url.clear();
        self.adapter = None;
        self.connect_started = false;
        self.connection = ConnectionState::disconnected("not connected");
        self.status = "Disconnected. Find the host again in Network.".into();
        self.save_settings();
    }

    pub(crate) fn back_to_picker(&mut self) {
        self.stop_server();
        self.local_state = None;
        self.pairing = None;
        self.host_db = None;
        self.adapter = None;
        self.is_host = false;
        self.is_standalone = false;
        self.settings.role = None;
        self.save_settings();
        self.phase = Phase::Picker;
        self.connection = ConnectionState::disconnected("not set up yet");
        self.status = "Choose how to use this computer.".into();
    }

    pub(crate) fn choose_host(&mut self) {
        match self.enter_host() {
            Ok(()) => {
                self.save_settings();
                self.phase = Phase::Running;
                self.screen = Screen::Notes;
                self.status = "This computer is now the host. Open Network to pair others.".into();
            }
            Err(e) => {
                self.status = e;
            }
        }
    }

    pub(crate) fn choose_standalone(&mut self) {
        match self.enter_standalone() {
            Ok(()) => {
                self.save_settings();
                self.phase = Phase::Running;
                self.screen = Screen::Notes;
                self.status = "Standalone — your notes stay on this computer.".into();
            }
            Err(e) => {
                self.status = e;
            }
        }
    }

    /// Background reconnect to the saved host (saved role/token).
    /// Runs on a worker thread so the window never freezes on a
    /// dead host; the outcome is polled in `update`.
    pub(crate) fn attempt_saved_connection(&mut self) {
        if self.connect_started || self.adapter.is_some() || self.connect_rx.is_some() {
            return;
        }
        let (Some(base_url), Some(host_id)) = (
            self.settings.last_base_url.clone(),
            self.settings.last_host_id.clone(),
        ) else {
            return;
        };
        let Ok(Some(token)) = self.token_store.load(&host_id) else {
            return;
        };
        if self.selected_base_url.is_empty() {
            self.selected_base_url = base_url.clone();
        }
        self.connect_started = true;
        let device_id = self.device_id.clone();
        let (tx, rx) = std::sync::mpsc::channel::<ConnectOutcome>();
        std::thread::spawn(move || {
            let outcome = try_saved_connect(base_url, host_id, token, device_id);
            let _ = tx.send(outcome);
        });
        self.connect_rx = Some(rx);
    }

    pub(crate) fn poll_connect_outcome(&mut self) {
        let Some(rx) = &self.connect_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(outcome) => {
                self.connect_rx = None;
                match outcome.client {
                    Some(client) => {
                        self.finish_connect(
                            client,
                            &outcome.host_name,
                            &outcome.host_id,
                            &outcome.device_id,
                        );
                    }
                    None => {
                        self.connection = ConnectionState::disconnected("saved host unreachable");
                        self.status = format!(
                            "Could not reach the saved host: {}. Open Network to retry.",
                            outcome.error
                        );
                        if self.phase == Phase::Running && self.screen == Screen::Notes {
                            self.screen = Screen::Network;
                        }
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.connect_rx = None;
            }
        }
    }
}

fn try_saved_connect(
    base_url: String,
    host_id: String,
    token: String,
    device_id: String,
) -> ConnectOutcome {
    let mut outcome = ConnectOutcome {
        client: None,
        host_name: String::new(),
        host_id: host_id.clone(),
        device_id,
        error: String::new(),
    };
    let client = match LanClient::new(base_url).map(|c| c.with_token(token)) {
        Ok(client) => client,
        Err(e) => {
            outcome.error = e.to_string();
            return outcome;
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            outcome.error = e.to_string();
            return outcome;
        }
    };
    match runtime.block_on(client.health()) {
        Ok(info) => {
            outcome.host_name = info.host_name;
            outcome.client = Some(client);
        }
        Err(e) => {
            outcome.error = e.to_string();
        }
    }
    outcome
}
