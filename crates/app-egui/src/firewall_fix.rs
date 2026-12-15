//! Windows network-profile + firewall repair, one click.
//!
//! Two silent blockers stop discovery on a fresh Windows install:
//! the Wi-Fi network classified as Public (Private-scoped rules then
//! don't apply) and no inbound firewall rule for this app. Windows
//! requires explicit user consent for both, so this offers one
//! button that asks for elevation once (UAC), applies both fixes in
//! a single elevated script, and falls back to showing the exact
//! commands to copy. Shape follows the proven stride `firewall`
//! module: a worker thread owns the slow privileged step, the UI
//! polls for the report.

#![cfg_attr(not(windows), allow(dead_code))]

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
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(ProbeOutcome::Probed(platform::probe()));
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

#[cfg(windows)]
mod platform {
    use super::{parse_profile_line, Probe};
    use std::process::Command;

    pub fn probe() -> Probe {
        Probe {
            profile: probe_profile(),
            rules_ok: rule_enabled(super::RULE_NAME) && rule_enabled(super::DISCOVERY_RULE_NAME),
        }
    }

    fn probe_profile() -> Option<super::NetProfile> {
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-NetConnectionProfile | ForEach-Object { \"$($_.InterfaceAlias)|$($_.NetworkCategory)\" }",
            ])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines().next().and_then(parse_profile_line)
    }

    fn rule_enabled(name: &str) -> bool {
        let Ok(output) = Command::new("netsh")
            .args([
                "advfirewall",
                "firewall",
                "show",
                "rule",
                &format!("name={name}"),
            ])
            .output()
        else {
            return false;
        };
        let text = String::from_utf8_lossy(&output.stdout);
        output.status.success() && text.contains(name) && text.contains("Enabled: Yes")
    }

    pub fn fix(make_private_alias: Option<&str>, exe: &str, port: u16) -> Result<(), String> {
        if exe.is_empty() {
            return Err("Could not find this program's path.".to_string());
        }
        let script = super::build_elevated_script(make_private_alias, exe, port);
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .map_err(|e| format!("Could not ask for permission: {e}"))?;
        if output.status.success() {
            Ok(())
        } else {
            let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            Err(if message.is_empty() {
                "Permission was dismissed or the fix failed.".to_string()
            } else {
                message
            })
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::Probe;

    pub fn probe() -> Probe {
        Probe::default()
    }

    pub fn fix(_alias: Option<&str>, _exe: &str, _port: u16) -> Result<(), String> {
        Err("Windows only.".to_string())
    }
}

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
}
