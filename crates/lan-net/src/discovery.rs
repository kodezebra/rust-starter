use crate::config::LanConfig;
use crate::error::{NetError, Result};
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::{BTreeMap, HashMap};
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct DiscoveredHost {
    pub host_name: String,
    pub host_id: String,
    pub base_url: String,
}

/// Owns the mDNS daemon for as long as the host advertises.
/// Dropping it sends TTL-0 goodbye packets so peers prune us
/// immediately instead of waiting for record expiry.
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

impl Drop for Advertiser {
    fn drop(&mut self) {
        let _ = self.daemon.shutdown();
    }
}

/// Continuous mDNS browser (the stride/Syncthing pattern): start
/// once, then `poll()` each UI frame. Hosts are keyed by their
/// stable `host_id` TXT property — addresses can change (DHCP,
/// interface hops), identity doesn't — and removals prune entries.
pub struct Browser {
    daemon: ServiceDaemon,
    receiver: mdns_sd::Receiver<ServiceEvent>,
    found: BTreeMap<String, DiscoveredHost>,
    fullname_to_key: HashMap<String, String>,
}

impl Browser {
    pub fn start(config: &LanConfig) -> Result<Self> {
        let daemon =
            ServiceDaemon::new().map_err(|e| NetError::discovery(format!("daemon: {e}")))?;
        let receiver = daemon
            .browse(&config.mdns_type())
            .map_err(|e| NetError::discovery(format!("browse: {e}")))?;
        Ok(Self {
            daemon,
            receiver,
            found: BTreeMap::new(),
            fullname_to_key: HashMap::new(),
        })
    }

    /// Drain pending events without blocking.
    pub fn poll(&mut self) {
        while let Ok(event) = self.receiver.try_recv() {
            match event {
                ServiceEvent::ServiceResolved(info) => {
                    if let Some(host) = resolved_to_host(&info) {
                        let key = if host.host_id.is_empty() {
                            info.fullname.clone()
                        } else {
                            host.host_id.clone()
                        };
                        self.fullname_to_key
                            .insert(info.fullname.clone(), key.clone());
                        self.found.insert(key, host);
                    }
                }
                ServiceEvent::ServiceRemoved(_, fullname) => {
                    if let Some(key) = self.fullname_to_key.remove(&fullname) {
                        // Another fullname may map to the same host id
                        // (renamed instance); only prune when no other
                        // fullname still points at it.
                        if !self.fullname_to_key.values().any(|k| k == &key) {
                            self.found.remove(&key);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub fn hosts(&self) -> Vec<DiscoveredHost> {
        let mut rows: Vec<DiscoveredHost> = self.found.values().cloned().collect();
        rows.sort_by(|a, b| {
            a.host_name
                .to_lowercase()
                .cmp(&b.host_name.to_lowercase())
                .then_with(|| a.base_url.cmp(&b.base_url))
        });
        rows
    }

    pub fn find_by_id(&self, host_id: &str) -> Option<DiscoveredHost> {
        self.found.get(host_id).cloned()
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.daemon.shutdown();
    }
}

/// One-shot browse kept for tests/headless checks; the UI uses
/// [`Browser`] continuously. Manual-IP connection in the client
/// covers networks without mDNS.
pub fn discover(config: &LanConfig, wait: Duration) -> Result<Vec<DiscoveredHost>> {
    let mut browser = Browser::start(config)?;
    let deadline = Instant::now() + wait;
    loop {
        browser.poll();
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(browser.hosts())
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

/// The machine's address on the way out to the LAN. Connecting a
/// UDP socket chooses a route without sending a packet (the
/// stride-proven trick) — deterministic where advertising every
/// interface (Docker bridges, VPNs, link-local IPv6) is not.
pub fn primary_local_ip() -> Option<Ipv4Addr> {
    for target in ["8.8.8.8:80", "1.1.1.1:80"] {
        let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else {
            continue;
        };
        if socket.connect(target).is_err() {
            continue;
        }
        if let Ok(local) = socket.local_addr() {
            if let IpAddr::V4(ip) = local.ip() {
                if !ip.is_loopback() && !ip.is_unspecified() {
                    return Some(ip);
                }
            }
        }
    }
    None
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
    let primary_ip = primary_local_ip();
    let addr_txt = primary_ip.map(|ip| ip.to_string()).unwrap_or_default();
    let properties: [(&str, &str); 5] = [
        ("host_id", host_id),
        ("host_name", host_name),
        ("app_id", &config.app_id),
        ("protocol", "1"),
        ("addr", &addr_txt),
    ];
    let service_type = config.mdns_type();
    let info = match primary_ip {
        Some(ip) => ServiceInfo::new(
            &service_type,
            &instance,
            &hostname,
            IpAddr::V4(ip),
            config.port,
            &properties[..],
        ),
        None => ServiceInfo::new(
            &service_type,
            &instance,
            &hostname,
            "",
            config.port,
            &properties[..],
        )
        .map(|info| info.enable_addr_auto()),
    }
    .map_err(|e| NetError::discovery(format!("invalid service: {e}")))?;
    let fullname = info.get_fullname().to_string();
    daemon
        .register(info)
        .map_err(|e| NetError::discovery(format!("register: {e}")))?;
    tracing::info!("advertising {fullname} on port {}", config.port);
    Ok(Advertiser { daemon, fullname })
}

fn address_rank(ip: &IpAddr) -> u32 {
    match ip {
        IpAddr::V4(v4) if v4.is_loopback() => 3,
        IpAddr::V4(v4) if v4.is_link_local() => 2,
        IpAddr::V4(_) => 0,
        IpAddr::V6(v6) if v6.is_loopback() => 3,
        IpAddr::V6(v6) if v6.is_unicast_link_local() => 2,
        IpAddr::V6(_) => 1,
    }
}

fn base_url_for(ip: &IpAddr, port: u16) -> String {
    match ip {
        IpAddr::V6(_) => format!("http://[{ip}]:{port}"),
        IpAddr::V4(_) => format!("http://{ip}:{port}"),
    }
}

fn resolved_to_host(info: &mdns_sd::ResolvedService) -> Option<DiscoveredHost> {
    let host_id = info
        .get_property_val_str("host_id")
        .unwrap_or_default()
        .to_string();
    // Prefer the address the host itself advertised as primary —
    // resolved address sets can also contain Docker/VPN/link-local
    // addresses that are unreachable from this client.
    let advertised = info
        .get_property_val_str("addr")
        .and_then(|text| text.trim().parse::<IpAddr>().ok());
    let address = advertised
        .or_else(|| {
            info.addresses
                .iter()
                .map(|a| a.to_ip_addr())
                .min_by_key(address_rank)
        })
        .or_else(|| info.addresses.iter().next().map(|a| a.to_ip_addr()))?;
    let instance = info.fullname.split('.').next().unwrap_or("PC").to_string();
    let host_name = info
        .get_property_val_str("host_name")
        .map(str::to_string)
        .unwrap_or(instance);
    Some(DiscoveredHost {
        host_name,
        host_id,
        base_url: base_url_for(&address, info.port),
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

    #[test]
    fn primary_ip_is_usable_when_present() {
        if let Some(ip) = primary_local_ip() {
            assert!(!ip.is_loopback() && !ip.is_unspecified());
        }
    }

    #[test]
    fn address_ranking_prefers_routable() {
        let v4: IpAddr = "192.168.1.10".parse().unwrap();
        let v6: IpAddr = "fe80::1".parse().unwrap();
        assert!(address_rank(&v4) < address_rank(&v6));
        assert_eq!(base_url_for(&v4, 8787), "http://192.168.1.10:8787");
        assert_eq!(base_url_for(&v6, 8787), "http://[fe80::1]:8787");
    }
}
