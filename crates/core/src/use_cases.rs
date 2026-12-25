//! Use cases (application services) over the repositories.
//!
//! Phase 0: stubs only. Each use case will orchestrate repository calls
//! and domain rules once the domain is implemented.

use crate::domain::Card;
use crate::repositories::CardRepository;

/// Lists all cards. Stub: returns an empty list.
pub fn list_cards<R: CardRepository>(_repo: &R) -> Result<Vec<Card>, String> {
    Ok(Vec::new())
}

/// Fetches a single card by id. Stub: always `None`.
pub fn get_card<R: CardRepository>(_repo: &R, _id: &str) -> Result<Option<Card>, String> {
    Ok(None)
}

/// Creates a new card. Stub: does nothing.
pub fn create_card<R: CardRepository>(_repo: &R, _card: &Card) -> Result<(), String> {
    Ok(())
}

/// Deletes a card by id. Stub: does nothing.
pub fn delete_card<R: CardRepository>(_repo: &R, _id: &str) -> Result<(), String> {
    Ok(())
}
