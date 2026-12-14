use crate::Result;
use std::{
    collections::HashMap,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Stores one device token per host. Tokens are credentials:
/// never log them, never commit them.
pub trait TokenStore: Send + Sync {
    fn save(&self, key: &str, token: &str) -> Result<()>;
    fn load(&self, key: &str) -> Result<Option<String>>;
    fn delete(&self, key: &str) -> Result<()>;
}

#[derive(Default)]
pub struct MemoryTokenStore {
    entries: Arc<Mutex<HashMap<String, String>>>,
}

impl MemoryTokenStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl TokenStore for MemoryTokenStore {
    fn save(&self, key: &str, token: &str) -> Result<()> {
        self.entries
            .lock()
            .expect("token store poisoned")
            .insert(key.to_string(), token.to_string());
        Ok(())
    }

    fn load(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .entries
            .lock()
            .expect("token store poisoned")
            .get(key)
            .cloned())
    }

    fn delete(&self, key: &str) -> Result<()> {
        self.entries
            .lock()
            .expect("token store poisoned")
            .remove(key);
        Ok(())
    }
}

/// Restricted-permissions file store under the platform data dir.
/// Portable fallback when no OS keyring is available (labs, CI).
pub struct FileTokenStore {
    dir: PathBuf,
}

impl FileTokenStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn path_for(&self, key: &str) -> PathBuf {
        let sanitized: String = key
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.dir.join(format!("{sanitized}.token"))
    }
}

impl TokenStore for FileTokenStore {
    fn save(&self, key: &str, token: &str) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let path = self.path_for(key);
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path)?;
        file.write_all(token.as_bytes())?;
        Ok(())
    }

    fn load(&self, key: &str) -> Result<Option<String>> {
        match std::fs::read_to_string(self.path_for(key)) {
            Ok(text) => Ok(Some(text.trim().to_string())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn delete(&self, key: &str) -> Result<()> {
        match std::fs::remove_file(self.path_for(key)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(feature = "keyring")]
pub struct KeyringTokenStore {
    service: String,
}

#[cfg(feature = "keyring")]
impl KeyringTokenStore {
    pub fn new(app_id: &str) -> Self {
        Self {
            service: format!("lan-net:{app_id}"),
        }
    }

    fn entry(&self, key: &str) -> Result<keyring::Entry> {
        keyring::Entry::new(&self.service, key)
            .map_err(|e| crate::NetError::TokenStore(format!("keyring unavailable: {e}")))
    }
}

#[cfg(feature = "keyring")]
impl TokenStore for KeyringTokenStore {
    fn save(&self, key: &str, token: &str) -> Result<()> {
        self.entry(key)?
            .set_password(token)
            .map_err(|e| crate::NetError::TokenStore(e.to_string()))
    }

    fn load(&self, key: &str) -> Result<Option<String>> {
        match self.entry(key)?.get_password() {
            Ok(token) => Ok(Some(token)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(crate::NetError::TokenStore(e.to_string())),
        }
    }

    fn delete(&self, key: &str) -> Result<()> {
        match self.entry(key)?.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(crate::NetError::TokenStore(e.to_string())),
        }
    }
}

/// Preferred store: OS keyring when the `keyring` feature is compiled in
/// and usable, otherwise the restricted file store.
pub fn default_token_store(app_id: &str, data_dir: &Path) -> Arc<dyn TokenStore> {
    let _ = app_id;
    #[cfg(feature = "keyring")]
    {
        let store = KeyringTokenStore::new(app_id);
        let probe_key = "__lan_net_probe__";
        if store.save(probe_key, "probe").is_ok() {
            let _ = store.delete(probe_key);
            tracing::debug!("using OS keyring token store");
            return Arc::new(store);
        }
        tracing::warn!("OS keyring unavailable, falling back to file token store");
    }
    Arc::new(FileTokenStore::new(data_dir.join("tokens")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_roundtrip() {
        let store = MemoryTokenStore::new();
        assert_eq!(store.load("host-1").unwrap(), None);
        store.save("host-1", "secret").unwrap();
        assert_eq!(store.load("host-1").unwrap(), Some("secret".into()));
        store.delete("host-1").unwrap();
        assert_eq!(store.load("host-1").unwrap(), None);
    }

    #[test]
    fn file_store_roundtrip_in_temp_dir() {
        let dir = std::env::temp_dir().join(format!("lan-net-test-{}", uuid::Uuid::new_v4()));
        let store = FileTokenStore::new(&dir);
        store.save("host/1", "secret").unwrap();
        assert_eq!(store.load("host/1").unwrap(), Some("secret".into()));
        store.delete("host/1").unwrap();
        assert_eq!(store.load("host/1").unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
