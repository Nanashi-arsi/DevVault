//! Repository traits (ports) for cards and tags.

use crate::domain::{Card, CardFilter, CardKind, Tag};
use crate::error::CoreResult;

/// Persistence port for all card kinds.
pub trait CardRepository {
    /// Inserts a card and its tags and children atomically.
    fn insert(&mut self, card: &Card) -> CoreResult<()>;
    /// Replaces a card's fields, tags, and children atomically.
    /// Returns `NotFound` when the card does not exist.
    fn update(&mut self, card: &Card) -> CoreResult<()>;
    /// Deletes a card. Returns `NotFound` when the card does not exist.
    fn delete(&mut self, kind: CardKind, id: &str) -> CoreResult<()>;
    fn get(&self, kind: CardKind, id: &str) -> CoreResult<Option<Card>>;
    /// Lists cards matching the filter, most recently updated first.
    fn list(&self, filter: &CardFilter) -> CoreResult<Vec<Card>>;
    /// Inserts new cards or replaces existing ones (matched by kind and id) in one transaction.
    fn upsert_all(&mut self, cards: &[Card]) -> CoreResult<()>;

    fn search(&self, text: &str) -> CoreResult<Vec<Card>> {
        self.list(&CardFilter {
            text: Some(text.to_string()),
            ..Default::default()
        })
    }

    fn list_by_tag(&self, tag: &str) -> CoreResult<Vec<Card>> {
        self.list(&CardFilter {
            tag: Some(tag.to_string()),
            ..Default::default()
        })
    }
}

/// Read port for tags.
pub trait TagRepository {
    /// All tags, sorted by name.
    fn list_tags(&self) -> CoreResult<Vec<Tag>>;
}
