use crate::config::LanConfig;
use crate::error::{NetError, Result};
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct DiscoveredHost {
    pub host_name: String,
    pub host_id: String,
    pub base_url: String,
}

/// Owns the mDNS daemon for as long as the host advertises.
pub struct Advertiser {
    daemon: ServiceDaemon,
    fullname: String,
}

impl Advertiser {
    pub fn fullname(&self) -> &str {
        &self.fullname
    }

    pub fn shutdown(&self) {
        let _ = self.daemon.shutdown();
    }
}

pub fn local_host_name() -> String {
    for var in ["HOSTNAME", "COMPUTERNAME"] {
        if let Ok(value) = std::env::var(var) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    "This PC".to_string()
}

fn dns_label(value: &str) -> String {
    let cleaned: String = value
        .trim()
        .chars()
        .map(|c| if c == '.' { '-' } else { c })
        .collect();
    if cleaned.is_empty() {
        "pc".to_string()
    } else {
        cleaned
    }
}

pub fn advertise(config: &LanConfig, host_id: &str, host_name: &str) -> Result<Advertiser> {
    let daemon = ServiceDaemon::new().map_err(|e| NetError::discovery(format!("daemon: {e}")))?;
    let instance = dns_label(host_name);
    let hostname = format!("{}.local.", dns_label(host_id));
    let properties: [(&str, &str); 4] = [
        ("host_id", host_id),
        ("host_name", host_name),
        ("app_id", &config.app_id),
        ("protocol", "1"),
    ];
    let service_type = config.mdns_type();
    let info = ServiceInfo::new(
        &service_type,
        &instance,
        &hostname,
        "",
        config.port,
        &properties[..],
    )
    .map_err(|e| NetError::discovery(format!("invalid service: {e}")))?
    .enable_addr_auto();
    let fullname = info.get_fullname().to_string();
    daemon
        .register(info)
        .map_err(|e| NetError::discovery(format!("register: {e}")))?;
    tracing::info!("advertising {fullname} on port {}", config.port);
    Ok(Advertiser { daemon, fullname })
}

/// Browse for `wait`, returning every resolved host (deduplicated).
/// Manual-IP connection in the client covers networks without mDNS.
pub fn discover(config: &LanConfig, wait: Duration) -> Result<Vec<DiscoveredHost>> {
    let daemon = ServiceDaemon::new().map_err(|e| NetError::discovery(format!("daemon: {e}")))?;
    let receiver = daemon
        .browse(&config.mdns_type())
        .map_err(|e| NetError::discovery(format!("browse: {e}")))?;
    let deadline = Instant::now() + wait;
    let mut by_fullname: HashMap<String, DiscoveredHost> = HashMap::new();
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        match receiver.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                if let Some(host) = resolved_to_host(&info) {
                    by_fullname.insert(info.fullname.clone(), host);
                }
            }
            Ok(_) => continue,
            Err(_) => break,
        }
    }
    let _ = daemon.shutdown();
    Ok(by_fullname.into_values().collect())
}

fn resolved_to_host(info: &mdns_sd::ResolvedService) -> Option<DiscoveredHost> {
    let address = info
        .addresses
        .iter()
        .find(|a| a.is_ipv4())
        .or_else(|| info.addresses.iter().next())?;
    let host_id = info
        .get_property_val_str("host_id")
        .unwrap_or_default()
        .to_string();
    let instance = info.fullname.split('.').next().unwrap_or("PC").to_string();
    let host_name = info
        .get_property_val_str("host_name")
        .map(str::to_string)
        .unwrap_or(instance);
    Some(DiscoveredHost {
        host_name,
        host_id,
        base_url: format!("http://{address}:{}", info.port),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_drop_dots() {
        assert_eq!(dns_label("Office.PC"), "Office-PC");
        assert_eq!(dns_label(""), "pc");
    }
}
