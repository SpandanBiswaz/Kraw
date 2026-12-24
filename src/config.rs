use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Screen edge where the Kraw handle is docked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockEdge {
    Left,
    Right,
    Top,
    Bottom,
}

/// Persisted user configuration stored at `%APPDATA%/Kraw/config.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KrawConfig {
    /// Active screen edge (default: `Right`).
    pub edge: DockEdge,
    /// Normalized offset along the docked edge in `[0.0, 1.0]` (default: `0.40`).
    pub offset: f32,
    /// Whether Kraw starts automatically with Windows.
    pub auto_launch: bool,
}

impl Default for KrawConfig {
    fn default() -> Self {
        Self {
            edge: DockEdge::Right,
            offset: 0.40,
            auto_launch: false,
        }
    }
}

impl KrawConfig {
    pub fn config_path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(base).join("Kraw").join("config.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::config_path() else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)
    }
}
