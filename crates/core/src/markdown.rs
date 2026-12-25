//! Markdown parsing for import/export.
//!
//! Stub: the parser and serializer are implemented in a later phase.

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
