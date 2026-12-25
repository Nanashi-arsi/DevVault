//! Domain types for Dev Vault cards.
//!
//! Phase 0: type definitions only. Persistence, validation, and business
//! rules are not implemented yet.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// The kind of a card. Mirrors the sidebar sections of the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardKind {
    Snippet,
    Command,
    Error,
    Doc,
    Checklist,
}

/// Backwards-friendly alias used by older call sites.
pub type CardType = CardKind;

/// A tag attached to a card.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
}

impl Tag {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            name: name.into(),
        }
    }
}

/// A single vault card: a snippet, command, error/solution, doc, or checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub kind: CardKind,
    pub title: String,
    pub description: String,
    /// Programming language (snippets) or shell (commands). Empty otherwise.
    pub language: String,
    /// The card body: code, command text, error message, doc text, or list.
    pub code: String,
    pub tags: Vec<Tag>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Card {
    /// Creates an empty card of the given kind. Phase 0 stub: no validation.
    pub fn new(kind: CardKind, title: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: String::new(),
            kind,
            title: title.into(),
            description: String::new(),
            language: String::new(),
            code: String::new(),
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
}
