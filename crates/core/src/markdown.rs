//! Markdown parsing for import/export.
//!
//! Phase 0: stub only. The parser will turn Markdown documents (with
//! optional frontmatter) into cards and serialize cards back to Markdown.
//! No parsing is implemented yet.

use crate::domain::Card;

/// A parsed Markdown document: optional frontmatter fields plus body text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MarkdownDocument {
    pub title: String,
    pub description: String,
    pub language: String,
    pub tags: Vec<String>,
    pub body: String,
}

/// Parses Markdown source into a document. Stub: returns an empty document.
pub fn parse(_source: &str) -> MarkdownDocument {
    MarkdownDocument::default()
}

/// Converts a card into a Markdown document. Stub: returns an empty document.
pub fn card_to_markdown(_card: &Card) -> MarkdownDocument {
    MarkdownDocument::default()
}

/// Serializes a card to Markdown text. Stub: returns an empty string.
pub fn serialize_card(_card: &Card) -> String {
    String::new()
}
