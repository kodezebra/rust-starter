use lan_net::LanConfig;
use std::path::{Path, PathBuf};

/// The one place a cloned starter changes its product identity.
/// Everything product-shaped (app id, discovery name, port, db file)
/// is set here; delete the notes modules and write yours.
#[derive(Clone, Debug)]
pub struct ProductConfig {
    pub lan: LanConfig,
    pub db_name: String,
}

impl ProductConfig {
    /// Example identity for the notes starter. Change for a real product.
    pub fn notes_example() -> Self {
        Self {
            lan: LanConfig::new("com.example.notes", "Notes Starter", "_notes._tcp"),
            db_name: "notes-starter.db".to_string(),
        }
    }

    pub fn db_path(&self, data_dir: &Path) -> PathBuf {
        data_dir.join(&self.db_name)
    }

    pub fn bind_addr(&self) -> std::net::SocketAddr {
        format!("0.0.0.0:{}", self.lan.port)
            .parse()
            .expect("valid bind address")
    }
}

/// Platform data dir for the starter (`%APPDATA%`, `~/Library/…`, `~/.local/share/…`).
pub fn default_data_dir() -> PathBuf {
    let base = dirs::data_dir()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    base.join("notes-starter")
}
