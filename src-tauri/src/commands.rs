//! Tauri commands exposing card and tag use cases to the UI.

use dev_vault_core::domain::{Card, CardFilter, CardKind, Tag};
use dev_vault_core::transfer::{self, ImportReport};
use dev_vault_core::use_cases;
use tauri::State;

use crate::settings::{self, Settings};
use crate::AppState;

type CmdResult<T> = Result<T, String>;

fn to_message<E: std::fmt::Display>(err: E) -> String {
    err.to_string()
}

#[tauri::command]
pub fn list_cards(state: State<'_, AppState>, filter: Option<CardFilter>) -> CmdResult<Vec<Card>> {
    let store = state.store.lock().map_err(to_message)?;
    use_cases::list_cards(&*store, filter.unwrap_or_default()).map_err(to_message)
}

#[tauri::command]
pub fn search_cards(state: State<'_, AppState>, text: String) -> CmdResult<Vec<Card>> {
    let store = state.store.lock().map_err(to_message)?;
    use_cases::search_cards(&*store, &text).map_err(to_message)
}

#[tauri::command]
pub fn get_card(state: State<'_, AppState>, kind: CardKind, id: String) -> CmdResult<Option<Card>> {
    let store = state.store.lock().map_err(to_message)?;
    use_cases::get_card(&*store, kind, &id).map_err(to_message)
}

#[tauri::command]
pub fn create_card(state: State<'_, AppState>, card: Card) -> CmdResult<Card> {
    let mut store = state.store.lock().map_err(to_message)?;
    use_cases::create_card(&mut *store, card).map_err(to_message)
}

#[tauri::command]
pub fn update_card(state: State<'_, AppState>, card: Card) -> CmdResult<Card> {
    let mut store = state.store.lock().map_err(to_message)?;
    use_cases::update_card(&mut *store, card).map_err(to_message)
}

#[tauri::command]
pub fn delete_card(state: State<'_, AppState>, kind: CardKind, id: String) -> CmdResult<()> {
    let mut store = state.store.lock().map_err(to_message)?;
    use_cases::delete_card(&mut *store, kind, &id).map_err(to_message)
}

#[tauri::command]
pub fn list_tags(state: State<'_, AppState>) -> CmdResult<Vec<Tag>> {
    let store = state.store.lock().map_err(to_message)?;
    use_cases::list_tags(&*store).map_err(to_message)
}

#[tauri::command]
pub fn export_json(state: State<'_, AppState>, path: String) -> CmdResult<()> {
    let store = state.store.lock().map_err(to_message)?;
    let json = transfer::export_json(&*store).map_err(to_message)?;
    std::fs::write(&path, json).map_err(to_message)
}

#[tauri::command]
pub fn export_markdown(state: State<'_, AppState>, dir: String) -> CmdResult<usize> {
    let store = state.store.lock().map_err(to_message)?;
    transfer::export_markdown_dir(&*store, std::path::Path::new(&dir)).map_err(to_message)
}

#[tauri::command]
pub fn import_json(state: State<'_, AppState>, path: String) -> CmdResult<ImportReport> {
    let text = std::fs::read_to_string(&path).map_err(to_message)?;
    let mut store = state.store.lock().map_err(to_message)?;
    transfer::import_json(&mut *store, &text).map_err(to_message)
}

#[tauri::command]
pub fn import_folder(state: State<'_, AppState>, dir: String) -> CmdResult<ImportReport> {
    let mut store = state.store.lock().map_err(to_message)?;
    transfer::import_folder(&mut *store, std::path::Path::new(&dir)).map_err(to_message)
}

#[tauri::command]
pub fn scan_inbox(state: State<'_, AppState>) -> CmdResult<ImportReport> {
    let dir = {
        let settings = state.settings.lock().map_err(to_message)?;
        settings::inbox_dir(&state.data_dir, &settings)
    };
    std::fs::create_dir_all(&dir).map_err(to_message)?;
    let mut store = state.store.lock().map_err(to_message)?;
    transfer::import_folder(&mut *store, &dir).map_err(to_message)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> CmdResult<Settings> {
    let settings = state.settings.lock().map_err(to_message)?;
    Ok(settings.clone())
}

#[tauri::command]
pub fn set_inbox_path(state: State<'_, AppState>, path: Option<String>) -> CmdResult<Settings> {
    let mut settings = state.settings.lock().map_err(to_message)?;
    settings.inbox_path = path.map(|p| p.trim().to_string()).filter(|p| !p.is_empty());
    settings::save(&state.data_dir, &settings)?;
    Ok(settings.clone())
}

#[tauri::command]
pub fn set_inbox_auto_scan(state: State<'_, AppState>, enabled: bool) -> CmdResult<Settings> {
    let mut settings = state.settings.lock().map_err(to_message)?;
    settings.inbox_auto_scan = enabled;
    settings::save(&state.data_dir, &settings)?;
    Ok(settings.clone())
}

#[tauri::command]
pub fn set_language(state: State<'_, AppState>, language: String) -> CmdResult<Settings> {
    if !settings::SUPPORTED_LANGUAGES.contains(&language.as_str()) {
        return Err(format!("unsupported language: {language}"));
    }
    let mut settings = state.settings.lock().map_err(to_message)?;
    settings.language = language;
    settings::save(&state.data_dir, &settings)?;
    Ok(settings.clone())
}
