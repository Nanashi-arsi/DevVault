//! App settings stored as JSON next to the database in the app data directory.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "settings.json";
const DEFAULT_INBOX_DIR: &str = "inbox";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// User-chosen inbox folder. `None` means the default folder under the app data directory.
    pub inbox_path: Option<String>,
    /// Scan the inbox once at startup.
    pub inbox_auto_scan: bool,
}

pub fn load(data_dir: &Path) -> Settings {
    std::fs::read_to_string(data_dir.join(SETTINGS_FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(data_dir: &Path, settings: &Settings) -> Result<(), String> {
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(data_dir.join(SETTINGS_FILE), text).map_err(|e| e.to_string())
}

pub fn inbox_dir(data_dir: &Path, settings: &Settings) -> PathBuf {
    settings
        .inbox_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| data_dir.join(DEFAULT_INBOX_DIR))
}
