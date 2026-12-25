//! Dev Vault Tauri backend: app state, window setup, and command registration.

pub mod commands;
pub mod settings;

use std::path::PathBuf;
use std::sync::Mutex;

use dev_vault_core::sqlite::SqliteStore;
use dev_vault_core::transfer;
use serde::Serialize;
use tauri::Manager;

const DB_FILE: &str = "devvault.db";

/// Application state shared across Tauri commands.
pub struct AppState {
    pub store: Mutex<SqliteStore>,
    pub settings: Mutex<settings::Settings>,
    pub data_dir: PathBuf,
}

/// Static info about the running app, returned to the UI.
#[derive(Debug, Clone, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Dev Vault".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
fn health_check(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.health_check().map_err(|e| e.to_string())?;
    Ok("ok".to_string())
}

/// Builds and runs the Tauri application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let settings = settings::load(&dir);
            let inbox = settings::inbox_dir(&dir, &settings);
            let _ = std::fs::create_dir_all(&inbox);
            let mut store = SqliteStore::open(dir.join(DB_FILE))?;
            if settings.inbox_auto_scan {
                if let Err(err) = transfer::import_folder(&mut store, &inbox) {
                    eprintln!("inbox scan at startup failed: {err}");
                }
            }
            app.manage(AppState {
                store: Mutex::new(store),
                settings: Mutex::new(settings),
                data_dir: dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            health_check,
            commands::list_cards,
            commands::search_cards,
            commands::get_card,
            commands::create_card,
            commands::update_card,
            commands::delete_card,
            commands::list_tags,
            commands::export_json,
            commands::export_markdown,
            commands::import_json,
            commands::import_folder,
            commands::scan_inbox,
            commands::get_settings,
            commands::set_inbox_path,
            commands::set_inbox_auto_scan,
            commands::set_language,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Dev Vault");
}
