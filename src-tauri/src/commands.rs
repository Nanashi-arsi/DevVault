//! Tauri commands exposing card and tag use cases to the UI.

use dev_vault_core::domain::{Card, CardFilter, CardKind, Tag};
use dev_vault_core::use_cases;
use tauri::State;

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
