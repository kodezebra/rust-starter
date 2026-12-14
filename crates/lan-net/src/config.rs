pub const DEFAULT_PORT: u16 = 8787;

/// Product-supplied identity for one LAN application.
///
/// A new product changes these four values and reuses everything else.
#[derive(Clone, Debug)]
pub struct LanConfig {
    pub app_id: String,
    pub display_name: String,
    /// mDNS service type without domain, e.g. `_notes._tcp`.
    pub service_type: String,
    pub port: u16,
}

impl LanConfig {
    pub fn new(
        app_id: impl Into<String>,
        display_name: impl Into<String>,
        service_type: impl Into<String>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            display_name: display_name.into(),
            service_type: service_type.into(),
            port: DEFAULT_PORT,
        }
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// Fully-qualified mDNS type, e.g. `_notes._tcp.local.`.
    pub fn mdns_type(&self) -> String {
        let trimmed = self.service_type.trim().trim_end_matches('.');
        if trimmed.ends_with(".local") {
            format!("{trimmed}.")
        } else {
            format!("{trimmed}.local.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mdns_type_gets_local_domain_once() {
        let c = LanConfig::new("com.example.notes", "Notes", "_notes._tcp");
        assert_eq!(c.mdns_type(), "_notes._tcp.local.");
        let c = LanConfig::new("com.example.notes", "Notes", "_notes._tcp.local.");
        assert_eq!(c.mdns_type(), "_notes._tcp.local.");
    }
}
