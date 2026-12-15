//! Background work that must never block or freeze the UI.
//!
//! Continuous mDNS browsing, notes revalidation polling with
//! backoff, saved-host reconnect retries, and host-side pairing
//! notices. Shape follows stride's sync service (worker thread,
//! backoff, manual-now reset), adapted to one-shot refresh threads
//! whose outcomes the UI drains each frame.

use crate::adapter::NotesAdapter;
use crate::app::{NotesApp, Phase};
use crate::startup::ConnectOutcome;
use app_core::domain::notes::Note;
use lan_net::connection::ConnectionState;
use lan_net::discovery::Browser;
use lan_net::LanClient;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use uuid::Uuid;

pub struct RefreshOutcome {
    search: String,
    result: Result<Vec<Note>, String>,
}

/// Delay before the next notes poll given consecutive failures.
pub fn poll_delay(failures: u32) -> Duration {
    match failures {
        0 | 1 => Duration::from_secs(5),
        2 => Duration::from_secs(10),
        3 => Duration::from_secs(30),
        _ => Duration::from_secs(60),
    }
}

/// Delay before the next saved-host reconnect attempt.
pub fn retry_delay(failures: u32) -> Duration {
    match failures {
        0 | 1 => Duration::from_secs(5),
        2 => Duration::from_secs(10),
        3 => Duration::from_secs(30),
        _ => Duration::from_secs(60),
    }
}

impl NotesApp {
    pub(crate) fn tick_background(&mut self) {
        self.poll_browsing();
        self.poll_refresh_outcome();
        self.maybe_poll_notes();
        self.maybe_retry_connection();
        self.check_new_devices();
    }

    pub(crate) fn ensure_browsing(&mut self) {
        if self.browser.is_some() || self.is_host || self.is_standalone {
            return;
        }
        match Browser::start(&self.config.lan) {
            Ok(browser) => {
                self.browser = Some(browser);
                self.poll_browsing();
            }
            Err(e) => {
                self.status = format!("Discovery unavailable: {e}");
            }
        }
    }

    pub(crate) fn restart_browsing(&mut self) {
        self.browser = None;
        self.hosts.clear();
        self.ensure_browsing();
        self.status = "Looking for other computers…".into();
    }

    fn poll_browsing(&mut self) {
        if let Some(browser) = &mut self.browser {
            browser.poll();
        }
        if let Some(browser) = &self.browser {
            self.hosts = browser.hosts();
        }
    }

    fn maybe_poll_notes(&mut self) {
        if self.phase != Phase::Running
            || self.adapter.is_none()
            || self.editor.is_some()
            || self.refresh_rx.is_some()
        {
            return;
        }
        if let Some(last) = self.last_poll_at {
            if last.elapsed() < poll_delay(self.poll_failures) {
                return;
            }
        }
        let Some(adapter) = self.adapter.clone() else {
            return;
        };
        let search = self.search.clone();
        self.last_poll_at = Some(Instant::now());
        let (tx, rx) = mpsc::channel::<RefreshOutcome>();
        std::thread::spawn(move || {
            let result = refresh_with(&adapter, &search);
            let _ = tx.send(RefreshOutcome { search, result });
        });
        self.refresh_rx = Some(rx);
    }

    fn poll_refresh_outcome(&mut self) {
        let Some(rx) = &self.refresh_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(outcome) => {
                self.refresh_rx = None;
                match outcome.result {
                    Ok(notes) => {
                        self.poll_failures = 0;
                        self.last_contact_at = Some(Instant::now());
                        if outcome.search == self.search {
                            self.notes = notes;
                        }
                    }
                    Err(message) => {
                        self.poll_failures += 1;
                        if message.to_lowercase().contains("unauthorized") {
                            self.adapter = None;
                            self.connection =
                                ConnectionState::disconnected("pairing rejected by host");
                            self.next_connect_retry = None;
                        } else if self.poll_failures == 1 {
                            self.status = format!("Could not refresh notes: {message}");
                        }
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.refresh_rx = None;
            }
        }
    }

    fn maybe_retry_connection(&mut self) {
        if self.phase != Phase::Running
            || self.adapter.is_some()
            || self.connect_rx.is_some()
            || self.is_host
            || self.is_standalone
            || self.settings.last_host_id.is_none()
        {
            return;
        }
        if let Some(at) = self.next_connect_retry {
            if Instant::now() >= at {
                self.next_connect_retry = None;
                self.attempt_saved_connection();
            }
        }
    }

    fn check_new_devices(&mut self) {
        if !self.is_host {
            return;
        }
        if let Some(last) = self.last_device_check {
            if last.elapsed() < Duration::from_secs(5) {
                return;
            }
        }
        self.last_device_check = Some(Instant::now());
        let Some(db) = self.host_db.clone() else {
            return;
        };
        let devices = {
            let conn = db.lock().expect("db lock poisoned");
            lan_net::registry::list_devices(&conn).unwrap_or_default()
        };
        let current: BTreeMap<String, String> = devices
            .into_iter()
            .filter(|d| !d.revoked)
            .map(|d| (d.id, d.name))
            .collect();
        match &self.device_ids_seen {
            None => {
                self.device_ids_seen = Some(current.keys().cloned().collect());
            }
            Some(seen) => {
                for (id, name) in &current {
                    if !seen.contains(id) {
                        self.status = format!("{name} connected.");
                    }
                }
                let mut updated: HashSet<String> = current.keys().cloned().collect();
                updated.extend(seen.iter().cloned());
                self.device_ids_seen = Some(updated);
            }
        }
    }
}

fn refresh_with(adapter: &NotesAdapter, search: &str) -> Result<Vec<Note>, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    adapter.list(&runtime, Some(search))
}

pub(crate) fn device_id_for(data_dir: &Path) -> String {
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

pub(crate) fn try_saved_connect(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delays_back_off_and_cap() {
        assert_eq!(poll_delay(0), Duration::from_secs(5));
        assert_eq!(poll_delay(2), Duration::from_secs(10));
        assert_eq!(poll_delay(3), Duration::from_secs(30));
        assert_eq!(poll_delay(99), Duration::from_secs(60));
        assert_eq!(retry_delay(1), Duration::from_secs(5));
        assert_eq!(retry_delay(99), Duration::from_secs(60));
    }
}
