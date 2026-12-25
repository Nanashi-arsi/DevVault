//! Repository traits (ports) for card and tag persistence.
//!
//! Phase 0: trait shapes only. The SQLite implementation lives in the
//! Tauri backend and is not implemented yet.

use crate::domain::{Card, Tag};

/// Persistence port for cards.
pub trait CardRepository {
    fn list(&self) -> Result<Vec<Card>, String>;
    fn get(&self, id: &str) -> Result<Option<Card>, String>;
    fn save(&self, card: &Card) -> Result<(), String>;
    fn delete(&self, id: &str) -> Result<(), String>;
}

/// Persistence port for tags.
pub trait TagRepository {
    fn list(&self) -> Result<Vec<Tag>, String>;
    fn save(&self, tag: &Tag) -> Result<(), String>;
    fn delete(&self, id: &str) -> Result<(), String>;
}
