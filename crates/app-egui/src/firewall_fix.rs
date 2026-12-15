//! Network-profile + firewall repair, one click.
//!
//! Silent blockers stop computers reaching each other: on Windows a
//! Public-classified Wi-Fi network (Private-scoped rules then don't
//! apply) or a missing inbound rule; on Linux a firewalld/ufw rule
//! missing for the listen port. Both need explicit user consent to
//! change, so this probes first (no elevation), then offers one
//! button that asks once (UAC / pkexec password prompt), applies
//! the scoped fix, and falls back to showing copyable commands.
//! Shape follows the proven stride `firewall` module: a worker
//! thread owns the slow privileged step, the UI polls for reports.

// Platform-specific probes/helpers are each used on exactly one OS,
// so the other OS's copy is legitimately unused there.
#![allow(dead_code)]

use crate::app::NotesApp;
use std::sync::mpsc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetProfile {
    pub alias: String,
    pub category: String,
}

#[derive(Clone, Debug, Default)]
pub struct Probe {
    pub profile: Option<NetProfile>,
    pub rules_ok: bool,
    /// Linux backend that manages the rules ("firewalld" / "ufw").
    pub backend: Option<String>,
}

pub enum ProbeOutcome {
    Probed(Probe),
    Fixed(Result<(), String>),
}

const RULE_NAME: &str = "Notes Starter";
const DISCOVERY_RULE_NAME: &str = "Notes Starter Discovery";

impl NotesApp {
    pub(crate) fn ensure_firewall_probe(&mut self) {
        if self.firewall_probe_started || self.firewall_rx.is_some() {
            return;
        }
        self.firewall_probe_started = true;
        self.firewall_busy = true;
        let port = self.config.lan.port;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(ProbeOutcome::Probed(platform::probe(port)));
        });
        self.firewall_rx = Some(rx);
    }

    pub(crate) fn start_firewall_fix(&mut self) {
        if self.firewall_busy || self.firewall_rx.is_some() {
            return;
        }
        let make_private_alias = self
            .firewall_probe
            .as_ref()
            .and_then(|p| p.profile.clone())
            .filter(|p| p.category == "Public")
            .map(|p| p.alias);
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let port = self.config.lan.port;
        self.firewall_busy = true;
        self.firewall_error = None;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = platform::fix(make_private_alias.as_deref(), &exe, port);
            let _ = tx.send(ProbeOutcome::Fixed(result));
        });
        self.firewall_rx = Some(rx);
    }

    pub(crate) fn poll_firewall(&mut self) {
        let Some(rx) = &self.firewall_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(ProbeOutcome::Probed(probe)) => {
                self.firewall_probe = Some(probe);
                self.firewall_busy = false;
                self.firewall_rx = None;
            }
            Ok(ProbeOutcome::Fixed(Ok(()))) => {
                self.firewall_busy = false;
                self.firewall_rx = None;
                self.firewall_error = None;
                // Re-probe so the UI shows the new state.
                self.firewall_probe = None;
                self.firewall_probe_started = false;
                self.status = "Windows network settings updated.".into();
            }
            Ok(ProbeOutcome::Fixed(Err(message))) => {
                self.firewall_busy = false;
                self.firewall_rx = None;
                self.firewall_error = Some(message);
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.firewall_rx = None;
                self.firewall_busy = false;
            }
        }
    }
}

fn ps_single_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// The elevated script body: optionally make the current network
/// Private, replace both firewall rules (Private profile only), in
/// a single UAC prompt.
pub fn build_elevated_script(make_private_alias: Option<&str>, exe: &str, port: u16) -> String {
    let mut commands: Vec<String> = Vec::new();
    if let Some(alias) = make_private_alias {
        commands.push(format!(
            "Set-NetConnectionProfile -InterfaceAlias {} -NetworkCategory Private",
            ps_single_quote(alias)
        ));
    }
    let program = exe.replace('"', "\"\"");
    for (name, protocol, local_port) in [
        (RULE_NAME, "TCP", port.to_string()),
        (DISCOVERY_RULE_NAME, "UDP", "5353".to_string()),
    ] {
        commands.push(format!(
            "netsh advfirewall firewall delete rule name=\"{name}\""
        ));
        commands.push(format!(
            "netsh advfirewall firewall add rule name=\"{name}\" dir=in action=allow program=\"{program}\" enable=yes profile=private protocol={protocol} localport={local_port}"
        ));
    }
    let inner = commands.join("; ");
    format!(
        "Start-Process powershell -Verb RunAs -Wait -ArgumentList @('-NoProfile','-Command',{})",
        ps_single_quote(&inner)
    )
}

/// Human fallback for an administrator terminal (cmd syntax).
pub fn fallback_command(exe: &str, port: u16) -> String {
    format!(
        "netsh advfirewall firewall add rule name=\"{RULE_NAME}\" dir=in action=allow program=\"{exe}\" enable=yes profile=private protocol=TCP localport={port} && netsh advfirewall firewall add rule name=\"{DISCOVERY_RULE_NAME}\" dir=in action=allow program=\"{exe}\" enable=yes profile=private protocol=UDP localport=5353"
    )
}

pub fn parse_profile_line(line: &str) -> Option<NetProfile> {
    let (alias, category) = line.trim().split_once('|')?;
    if alias.is_empty() || category.is_empty() {
        return None;
    }
    Some(NetProfile {
        alias: alias.to_string(),
        category: category.to_string(),
    })
}

/// True when a `firewall-cmd --list-ports` style listing contains
/// the wanted `port/proto` token.
pub fn port_listed(list_output: &str, wanted: &str) -> bool {
    list_output.split_whitespace().any(|p| p == wanted)
}

/// True when `ufw status` output has an ALLOW line for `wanted`
/// (e.g. `8787/tcp`).
pub fn ufw_allows(status_output: &str, wanted: &str) -> bool {
    status_output
        .lines()
        .any(|line| line.contains(wanted) && line.contains("ALLOW"))
}

/// Copyable terminal fallback for Linux, by detected backend.
pub fn linux_fallback_command(backend: Option<&str>, port: u16) -> String {
    match backend {
        Some("ufw") => format!("sudo ufw allow {port}/tcp && sudo ufw allow 5353/udp"),
        _ => format!(
            "sudo firewall-cmd --permanent --add-port={port}/tcp --add-port=5353/udp \
             && sudo firewall-cmd --reload"
        ),
    }
}

mod platform;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_includes_profile_and_both_rules() {
        let script = build_elevated_script(Some("Wi-Fi"), r"C:\Apps\notes-starter.exe", 8787);
        assert!(script.contains("Set-NetConnectionProfile"));
        assert!(script.contains("-NetworkCategory Private"));
        assert!(script.contains("profile=private"));
        assert!(script.contains("localport=8787"));
        assert!(script.contains("localport=5353"));
        assert!(script.contains("RunAs"));
    }

    #[test]
    fn script_without_profile_change_skips_set_profile() {
        let script = build_elevated_script(None, r"C:\Apps\notes.exe", 8787);
        assert!(!script.contains("Set-NetConnectionProfile"));
    }

    #[test]
    fn single_quotes_in_alias_are_escaped() {
        // Doubled for the inner script's single-quoted alias, then
        // again because the whole inner script is itself a
        // single-quoted literal in the outer elevation command.
        let script = build_elevated_script(Some("Bob's Wi-Fi"), "x.exe", 8787);
        assert!(script.contains("Bob''''s Wi-Fi"), "{script}");
    }

    #[test]
    fn parses_profile_lines() {
        let parsed = parse_profile_line("Wi-Fi|Public").expect("profile");
        assert_eq!(parsed.alias, "Wi-Fi");
        assert_eq!(parsed.category, "Public");
        assert!(parse_profile_line("garbage").is_none());
    }

    #[test]
    fn port_and_ufw_matchers() {
        let ports = "53/tcp 5353/udp 8787/tcp";
        assert!(port_listed(ports, "8787/tcp"));
        assert!(port_listed(ports, "5353/udp"));
        assert!(!port_listed(ports, "9999/tcp"));
        let ufw = "8787/tcp                   ALLOW       Anywhere\n5353/udp                   ALLOW       Anywhere";
        assert!(ufw_allows(ufw, "8787/tcp"));
        assert!(ufw_allows(ufw, "5353/udp"));
        assert!(!ufw_allows(ufw, "9999/tcp"));
    }

    #[test]
    fn linux_fallback_commands_by_backend() {
        let fw = linux_fallback_command(Some("firewalld"), 8787);
        assert!(fw.contains("--add-port=8787/tcp"), "{fw}");
        assert!(fw.contains("--add-port=5353/udp"), "{fw}");
        let uf = linux_fallback_command(Some("ufw"), 8787);
        assert!(uf.contains("ufw allow 8787/tcp"), "{uf}");
        assert!(uf.contains("ufw allow 5353/udp"), "{uf}");
    }
}
