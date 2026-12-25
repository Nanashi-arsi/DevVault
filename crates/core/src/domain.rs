//! Domain types for Dev Vault cards.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type Timestamp = DateTime<Utc>;

/// Current time truncated to millisecond precision, matching what storage keeps.
pub fn current_timestamp() -> Timestamp {
    DateTime::from_timestamp_millis(Utc::now().timestamp_millis()).expect("valid timestamp")
}

/// The kind of a card. Also the discriminator used by the storage layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardKind {
    Code,
    Command,
    Error,
    Doc,
    Checklist,
}

impl CardKind {
    pub const ALL: [CardKind; 5] = [
        CardKind::Code,
        CardKind::Command,
        CardKind::Error,
        CardKind::Doc,
        CardKind::Checklist,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            CardKind::Code => "code",
            CardKind::Command => "command",
            CardKind::Error => "error",
            CardKind::Doc => "doc",
            CardKind::Checklist => "checklist",
        }
    }
}

/// A tag as stored in the vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeCard {
    pub id: String,
    pub title: String,
    pub description: String,
    pub language: String,
    pub code: String,
    pub tags: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandEntry {
    pub id: String,
    pub title: String,
    pub description: String,
    pub command: String,
    pub shell: String,
    pub tags: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorSolution {
    pub id: String,
    pub title: String,
    pub description: String,
    pub error_text: String,
    pub solution: String,
    pub tags: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocLink {
    pub id: String,
    pub title: String,
    pub description: String,
    pub url: String,
    pub notes: String,
    pub tags: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistItem {
    pub id: String,
    pub position: i64,
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checklist {
    pub id: String,
    pub title: String,
    pub description: String,
    pub items: Vec<ChecklistItem>,
    pub tags: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Any card in the vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Card {
    Code(CodeCard),
    Command(CommandEntry),
    Error(ErrorSolution),
    Doc(DocLink),
    Checklist(Checklist),
}

impl Card {
    pub fn kind(&self) -> CardKind {
        match self {
            Card::Code(_) => CardKind::Code,
            Card::Command(_) => CardKind::Command,
            Card::Error(_) => CardKind::Error,
            Card::Doc(_) => CardKind::Doc,
            Card::Checklist(_) => CardKind::Checklist,
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Card::Code(c) => c.id.as_str(),
            Card::Command(c) => c.id.as_str(),
            Card::Error(c) => c.id.as_str(),
            Card::Doc(c) => c.id.as_str(),
            Card::Checklist(c) => c.id.as_str(),
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Card::Code(c) => c.title.as_str(),
            Card::Command(c) => c.title.as_str(),
            Card::Error(c) => c.title.as_str(),
            Card::Doc(c) => c.title.as_str(),
            Card::Checklist(c) => c.title.as_str(),
        }
    }

    pub fn description(&self) -> &str {
        match self {
            Card::Code(c) => c.description.as_str(),
            Card::Command(c) => c.description.as_str(),
            Card::Error(c) => c.description.as_str(),
            Card::Doc(c) => c.description.as_str(),
            Card::Checklist(c) => c.description.as_str(),
        }
    }

    pub fn tags(&self) -> &[String] {
        match self {
            Card::Code(c) => c.tags.as_slice(),
            Card::Command(c) => c.tags.as_slice(),
            Card::Error(c) => c.tags.as_slice(),
            Card::Doc(c) => c.tags.as_slice(),
            Card::Checklist(c) => c.tags.as_slice(),
        }
    }

    pub fn tags_mut(&mut self) -> &mut Vec<String> {
        match self {
            Card::Code(c) => &mut c.tags,
            Card::Command(c) => &mut c.tags,
            Card::Error(c) => &mut c.tags,
            Card::Doc(c) => &mut c.tags,
            Card::Checklist(c) => &mut c.tags,
        }
    }

    pub fn created_at(&self) -> Timestamp {
        match self {
            Card::Code(c) => c.created_at,
            Card::Command(c) => c.created_at,
            Card::Error(c) => c.created_at,
            Card::Doc(c) => c.created_at,
            Card::Checklist(c) => c.created_at,
        }
    }

    pub fn updated_at(&self) -> Timestamp {
        match self {
            Card::Code(c) => c.updated_at,
            Card::Command(c) => c.updated_at,
            Card::Error(c) => c.updated_at,
            Card::Doc(c) => c.updated_at,
            Card::Checklist(c) => c.updated_at,
        }
    }
}

/// Query filter for listing and searching cards. Empty fields match everything.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardFilter {
    pub kind: Option<CardKind>,
    /// Case-insensitive substring match over the searchable text fields.
    pub text: Option<String>,
    /// Tag name, case-insensitive.
    pub tag: Option<String>,
}
