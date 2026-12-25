//! Dev Vault Tauri backend.
//!
//! Phase 0 skeleton: app state, a couple of stub commands, and a SQLite
//! handle. No domain features are implemented yet.

use std::sync::Mutex;

use rusqlite::Connection;
use serde::Serialize;

/// Application state shared across Tauri commands.
pub struct AppState {
    /// SQLite connection. Phase 0 stub: an in-memory database; the real
    /// file-backed database (optionally SQLCipher-encrypted) comes later.
    pub db: Mutex<Connection>,
}

impl AppState {
    fn new() -> Self {
        let db = Connection::open_in_memory().expect("failed to open stub SQLite database");
        Self {
            db: Mutex::new(db),
        }
    }
}

/// Static info about the running app, returned to the UI.
#[derive(Debug, Clone, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
}

/// Returns static app information. Stub command.
#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Dev Vault".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

/// Checks that the SQLite stub is reachable. Stub command.
#[tauri::command]
fn health_check(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.execute_batch("SELECT 1;")
        .map_err(|e| e.to_string())?;
    Ok("ok".to_string())
}

/// Builds and runs the Tauri application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![app_info, health_check])
        .run(tauri::generate_context!())
        .expect("error while running Dev Vault");
}
