//! Per-OS firewall probe/fix implementations.
//!
//! Both real platforms follow the same rule (proven in stride):
//! probe unprivileged first, and only elevate — one OS permission
//! prompt from the button the user just clicked — when a rule is
//! actually missing. Never disable the system firewall.

#[cfg(windows)]
use super::parse_profile_line;
use super::Probe;
#[cfg(any(windows, target_os = "linux"))]
use std::process::Command;

// ---------------- Windows (netsh via one UAC prompt) ----------------

#[cfg(windows)]
pub fn probe(_port: u16) -> Probe {
    Probe {
        profile: probe_profile(),
        rules_ok: rule_enabled(super::RULE_NAME) && rule_enabled(super::DISCOVERY_RULE_NAME),
        backend: None,
    }
}

#[cfg(windows)]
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

#[cfg(windows)]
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

#[cfg(windows)]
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

// ---------------- Linux (firewalld / ufw via pkexec) ----------------

#[cfg(target_os = "linux")]
pub fn probe(port: u16) -> Probe {
    use super::{port_listed, ufw_allows};
    if firewalld_active() {
        let zone = default_zone();
        let ports =
            command_text("firewall-cmd", &["--zone", &zone, "--list-ports"]).unwrap_or_default();
        Probe {
            profile: None,
            rules_ok: port_listed(&ports, &format!("{port}/tcp"))
                && port_listed(&ports, "5353/udp"),
            backend: Some("firewalld".to_string()),
        }
    } else if ufw_enabled() {
        let status = command_text("ufw", &["status"]).unwrap_or_default();
        Probe {
            profile: None,
            rules_ok: ufw_allows(&status, &format!("{port}/tcp"))
                && ufw_allows(&status, "5353/udp"),
            backend: Some("ufw".to_string()),
        }
    } else {
        // No managed firewall is enforcing rules we can see.
        Probe {
            profile: None,
            rules_ok: true,
            backend: None,
        }
    }
}

#[cfg(target_os = "linux")]
pub fn fix(_make_private_alias: Option<&str>, _exe: &str, port: u16) -> Result<(), String> {
    if firewalld_active() {
        let zone = default_zone();
        elevate(
            "firewall-cmd",
            &[
                "--permanent".to_string(),
                format!("--zone={zone}"),
                format!("--add-port={port}/tcp"),
                "--add-port=5353/udp".to_string(),
            ],
        )?;
        elevate("firewall-cmd", &["--reload".to_string()])?;
        return Ok(());
    }
    if ufw_enabled() {
        elevate("ufw", &["allow".to_string(), format!("{port}/tcp")])?;
        elevate("ufw", &["allow".to_string(), "5353/udp".to_string()])?;
        return Ok(());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn elevate(program: &str, args: &[String]) -> Result<(), String> {
    use std::io::Read;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let mut child = Command::new("pkexec")
        .arg(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "The password prompt tool (pkexec) is not available here. \
                 Use the command below in a terminal."
                    .to_string()
            } else {
                format!("Could not ask for permission: {e}")
            }
        })?;
    let deadline = Instant::now() + Duration::from_secs(120);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(100)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("The password prompt was not answered. No changes were made.".into());
            }
            Err(e) => return Err(format!("Could not ask for permission: {e}")),
        }
    };
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    if status.success() {
        return Ok(());
    }
    let message = stderr.trim();
    if !message.is_empty() {
        return Err(message.to_owned());
    }
    Err(match status.code() {
        Some(126) => "Permission was dismissed. No changes were made.".to_string(),
        Some(127) => "Permission was refused. No changes were made.".to_string(),
        Some(code) => format!("The firewall command failed with exit code {code}."),
        None => "The firewall command was stopped.".to_string(),
    })
}

#[cfg(target_os = "linux")]
fn command_text(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn firewalld_active() -> bool {
    command_text("systemctl", &["is-active", "firewalld"]).is_some_and(|out| out.trim() == "active")
}

#[cfg(target_os = "linux")]
fn default_zone() -> String {
    command_text("firewall-cmd", &["--get-default-zone"])
        .map(|out| out.trim().to_owned())
        .filter(|zone| !zone.is_empty())
        .unwrap_or_else(|| "public".to_string())
}

#[cfg(target_os = "linux")]
fn ufw_enabled() -> bool {
    let enabled = std::fs::read_to_string("/etc/ufw/ufw.conf")
        .map(|text| text.lines().any(|l| l.trim() == "ENABLED=yes"))
        .unwrap_or(false);
    enabled
        && command_text("systemctl", &["is-active", "ufw"])
            .is_some_and(|out| out.trim() == "active")
}

// ---------------- Other platforms: nothing to probe or fix ----------------

#[cfg(not(any(windows, target_os = "linux")))]
pub fn probe(_port: u16) -> Probe {
    Probe::default()
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn fix(_alias: Option<&str>, _exe: &str, _port: u16) -> Result<(), String> {
    Err("Not supported on this system.".to_string())
}
