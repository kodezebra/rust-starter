/// Client-side connection lifecycle, shown verbatim in the UI so
/// connection problems are visible instead of mysterious.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    Standalone,
    Disconnected {
        reason: String,
    },
    Discovered {
        base_url: String,
        host_name: String,
    },
    Connected {
        base_url: String,
        host_name: String,
        device_id: String,
    },
}

impl ConnectionState {
    pub fn disconnected(reason: impl Into<String>) -> Self {
        Self::Disconnected {
            reason: reason.into(),
        }
    }

    pub fn is_connected(&self) -> bool {
        matches!(self, Self::Connected { .. })
    }

    pub fn label(&self) -> String {
        match self {
            Self::Standalone => "Standalone — data stays on this computer".to_string(),
            Self::Disconnected { reason } => format!("Disconnected — {reason}"),
            Self::Discovered { host_name, .. } => format!("Found {host_name} — not paired yet"),
            Self::Connected { host_name, .. } => format!("Connected to {host_name}"),
        }
    }
}
