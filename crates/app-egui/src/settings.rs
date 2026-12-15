use crate::args::Mode;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Host,
    Client,
    Standalone,
}

impl Role {
    pub fn from_mode(mode: Mode) -> Self {
        match mode {
            Mode::Host => Self::Host,
            Mode::Client => Self::Client,
            Mode::Standalone => Self::Standalone,
        }
    }
}

/// Everything the picker remembers between launches. Lives in the
/// data dir; users never edit it (a corrupt file falls back to the picker).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    pub role: Option<Role>,
    pub host_name: String,
    pub last_host_id: Option<String>,
    pub last_base_url: Option<String>,
    /// Desktop zoom choice, snapped to `theme::ZOOM_STEPS` when read.
    /// `serde(default)` keeps pre-zoom settings files loading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<f32>,
    /// Appearance choice ("light"/"dark"/"contrast", see
    /// `shared_ui::theme::Theme`); unknown spellings fall back to Light.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
}

impl Settings {
    /// The persisted zoom, snapped to the ladder; desktop default if unset
    /// or hand-edited out of range.
    pub fn zoom(&self) -> f32 {
        self.zoom
            .map(crate::theme::snap_zoom)
            .unwrap_or(crate::theme::DESKTOP_ZOOM)
    }

    /// The persisted appearance, Light for unset/unknown values so a
    /// hand-edited settings file never stops the app opening.
    pub fn theme(&self) -> shared_ui::theme::Theme {
        shared_ui::theme::Theme::parse(self.theme.as_deref().unwrap_or("light"))
    }

    pub fn path(data_dir: &Path) -> PathBuf {
        data_dir.join("settings.json")
    }

    pub fn load(data_dir: &Path) -> Self {
        let path = Self::path(data_dir);
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        match serde_json::from_str(&text) {
            Ok(settings) => settings,
            Err(e) => {
                tracing::warn!("ignoring corrupt settings {}: {e}", path.display());
                Self::default()
            }
        }
    }

    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::path(data_dir), text).map_err(|e| e.to_string())
    }
}

/// CLI flags (developers/tests) win over the saved picker choice.
pub fn initial_role(cli_mode: Option<Mode>, settings: &Settings) -> Option<Role> {
    cli_mode.map(Role::from_mode).or(settings.role)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        std::env::temp_dir().join(format!("notes-settings-test-{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn roundtrip_and_corrupt_fallback() {
        let dir = temp_dir();
        let mut settings = Settings::default();
        assert_eq!(settings.role, None);
        settings.role = Some(Role::Client);
        settings.last_base_url = Some("http://192.168.1.10:8787".into());
        settings.save(&dir).unwrap();
        let loaded = Settings::load(&dir);
        assert_eq!(loaded.role, Some(Role::Client));
        assert_eq!(
            loaded.last_base_url.as_deref(),
            Some("http://192.168.1.10:8787")
        );
        std::fs::write(Settings::path(&dir), "not json").unwrap();
        assert_eq!(Settings::load(&dir).role, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cli_mode_wins_over_saved_role() {
        let settings = Settings {
            role: Some(Role::Host),
            ..Default::default()
        };
        assert_eq!(
            initial_role(Some(Mode::Client), &settings),
            Some(Role::Client)
        );
        assert_eq!(initial_role(None, &settings), Some(Role::Host));
        assert_eq!(initial_role(None, &Settings::default()), None);
    }
}
