//! Database encryption: status, unlock with a passphrase, and enabling SQLCipher.
//!
//! The passphrase is never stored. It is needed at every start while encryption is on.

use std::path::{Path, PathBuf};

use dev_vault_core::domain::CardFilter;
use dev_vault_core::error::CoreError;
use dev_vault_core::sqlite::{encrypt_copy, sqlcipher_available, SqliteStore};
use dev_vault_core::use_cases;
use serde::Serialize;
use tauri::State;

use crate::commands::LOCKED;
use crate::{settings, AppState, DB_FILE};

const MIN_PASSPHRASE_LEN: usize = 8;
const TEMP_FILE: &str = "devvault.encrypted.tmp.db";
const PLAIN_BACKUP_FILE: &str = "devvault.plain-backup.db";
/// Returned when the passphrase is wrong. The UI maps it to a translated message.
pub const INVALID_PASSPHRASE: &str = "INVALID_PASSPHRASE";
const SIDECARS: [&str; 3] = ["", "-wal", "-shm"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityStatus {
    pub encrypted: bool,
    pub unlocked: bool,
    pub sqlcipher_available: bool,
}

fn to_message<E: std::fmt::Display>(err: E) -> String {
    err.to_string()
}

fn map_open_error(err: CoreError) -> String {
    match err {
        CoreError::InvalidKey => INVALID_PASSPHRASE.to_string(),
        other => other.to_string(),
    }
}

#[tauri::command]
pub fn get_security_status(state: State<'_, AppState>) -> Result<SecurityStatus, String> {
    let encrypted = state.settings.lock().map_err(to_message)?.encrypted;
    let unlocked = state.store.lock().map_err(to_message)?.is_some();
    Ok(SecurityStatus {
        encrypted,
        unlocked,
        sqlcipher_available: sqlcipher_available(),
    })
}

#[tauri::command]
pub fn unlock(state: State<'_, AppState>, passphrase: String) -> Result<(), String> {
    let mut guard = state.store.lock().map_err(to_message)?;
    if guard.is_some() {
        return Ok(());
    }
    let mut store =
        SqliteStore::open_encrypted(state.data_dir.join(DB_FILE), &passphrase).map_err(map_open_error)?;
    let settings = state.settings.lock().map_err(to_message)?.clone();
    crate::run_startup_scan(&mut store, &settings, &state.data_dir);
    *guard = Some(store);
    Ok(())
}

/// Encrypts the plain database. The plain file is kept as `devvault.plain-backup.db` and must be
/// deleted by the user once the encrypted database has been checked.
#[tauri::command]
pub fn enable_encryption(state: State<'_, AppState>, passphrase: String) -> Result<(), String> {
    if !sqlcipher_available() {
        return Err("This build has no SQLCipher support.".to_string());
    }
    if passphrase.chars().count() < MIN_PASSPHRASE_LEN {
        return Err(format!("The passphrase must be at least {MIN_PASSPHRASE_LEN} characters."));
    }

    let mut guard = state.store.lock().map_err(to_message)?;
    let plain = guard.take().ok_or_else(|| LOCKED.to_string())?;
    drop(plain);

    let db = state.data_dir.join(DB_FILE);
    if let Err(err) = migrate_to_encrypted(&state.data_dir, &passphrase) {
        // Nothing was swapped, so the plain database is still in place. Reopen it.
        *guard = SqliteStore::open(&db).ok();
        return Err(err);
    }

    let store = SqliteStore::open_encrypted(&db, &passphrase).map_err(map_open_error)?;
    *guard = Some(store);

    let mut settings = state.settings.lock().map_err(to_message)?;
    settings.encrypted = true;
    settings::save(&state.data_dir, &settings).map_err(|e| {
        format!("The database is encrypted, but the setting could not be saved: {e}")
    })
}

/// Copies the plain database into an encrypted file, checks the card count, then swaps the files.
fn migrate_to_encrypted(dir: &Path, passphrase: &str) -> Result<(), String> {
    let db = dir.join(DB_FILE);
    let temp = dir.join(TEMP_FILE);
    let backup = dir.join(PLAIN_BACKUP_FILE);
    if backup.exists() {
        return Err(format!("Backup file already exists: {}. Move it away first.", backup.display()));
    }
    remove_with_sidecars(&temp);

    encrypt_copy(&db, &temp, passphrase).map_err(to_message)?;

    let plain_count = card_count(&SqliteStore::open(&db).map_err(to_message)?)?;
    let encrypted_count = card_count(&SqliteStore::open_encrypted(&temp, passphrase).map_err(map_open_error)?)?;
    if plain_count != encrypted_count {
        remove_with_sidecars(&temp);
        return Err(format!(
            "The encrypted copy has {encrypted_count} cards, expected {plain_count}. Nothing was changed."
        ));
    }

    move_with_sidecars(&db, &backup)?;
    move_with_sidecars(&temp, &db)
}

fn card_count(store: &SqliteStore) -> Result<usize, String> {
    use_cases::list_cards(store, CardFilter::default())
        .map(|cards| cards.len())
        .map_err(to_message)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

fn move_with_sidecars(from: &Path, to: &Path) -> Result<(), String> {
    for suffix in SIDECARS {
        let source = with_suffix(from, suffix);
        if source.exists() {
            std::fs::rename(&source, with_suffix(to, suffix)).map_err(to_message)?;
        }
    }
    Ok(())
}

fn remove_with_sidecars(path: &Path) {
    for suffix in SIDECARS {
        let _ = std::fs::remove_file(with_suffix(path, suffix));
    }
}
