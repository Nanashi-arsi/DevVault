//! Import and export: JSON backups, Markdown folders, and inbox folders.
//!
//! JSON import matches cards by id (append or update) inside one transaction.
//! Folder import (Markdown and JSON files) skips content that already exists, matched by a
//! content hash, so re-scanning the same folder adds nothing.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::domain::{Card, CardFilter, Tag, Timestamp, current_timestamp};
use crate::error::{CoreError, CoreResult};
use crate::heuristics;
use crate::markdown;
use crate::repositories::{CardRepository, TagRepository};
use crate::use_cases::normalize_card;

pub const BACKUP_FORMAT_VERSION: u32 = 1;

/// Counts reported after an import or scan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// Cards added as new.
    pub imported: usize,
    /// Cards that already existed by id and were replaced (JSON import only).
    pub updated: usize,
    /// Cards skipped because identical content already exists.
    pub skipped: usize,
    /// One message per file or card that could not be imported.
    pub failed: Vec<String>,
}

/// The JSON backup document, format version 1.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub format_version: u32,
    pub exported_at: Timestamp,
    pub cards: Vec<Card>,
    pub tags: Vec<Tag>,
}

/// Serializes every card and tag to a pretty-printed JSON backup.
pub fn export_json<R: CardRepository + TagRepository>(repo: &R) -> CoreResult<String> {
    let backup = Backup {
        format_version: BACKUP_FORMAT_VERSION,
        exported_at: current_timestamp(),
        cards: repo.list(&CardFilter::default())?,
        tags: repo.list_tags()?,
    };
    serde_json::to_string_pretty(&backup).map_err(|e| CoreError::Storage(e.to_string()))
}

/// Parses and validates a backup. Any invalid card rejects the whole backup.
fn parse_backup(source: &str) -> CoreResult<Backup> {
    let value: serde_json::Value = serde_json::from_str(source)
        .map_err(|e| CoreError::Validation(format!("invalid JSON: {e}")))?;
    match value.get("formatVersion").and_then(|v| v.as_u64()) {
        Some(v) if v == u64::from(BACKUP_FORMAT_VERSION) => {}
        Some(v) => {
            return Err(CoreError::Validation(format!(
                "unsupported formatVersion {v}, expected {BACKUP_FORMAT_VERSION}"
            )));
        }
        None => return Err(CoreError::Validation("missing formatVersion".into())),
    }
    let mut backup: Backup = serde_json::from_value(value)
        .map_err(|e| CoreError::Validation(format!("invalid backup: {e}")))?;
    for card in backup.cards.iter_mut() {
        if card.id().trim().is_empty() {
            return Err(CoreError::Validation("card id must not be empty".into()));
        }
        normalize_card(card)?;
    }
    Ok(backup)
}

/// Imports a JSON backup. Cards are appended or updated by id in one transaction.
pub fn import_json<R: CardRepository>(repo: &mut R, source: &str) -> CoreResult<ImportReport> {
    let backup = parse_backup(source)?;
    let mut report = ImportReport::default();
    for card in &backup.cards {
        if repo.get(card.kind(), card.id())?.is_some() {
            report.updated += 1;
        } else {
            report.imported += 1;
        }
    }
    repo.upsert_all(&backup.cards)?;
    Ok(report)
}

/// Writes one Markdown file per card into `dir`. Returns the number of files written.
pub fn export_markdown_dir<R: CardRepository>(repo: &R, dir: &Path) -> CoreResult<usize> {
    fs::create_dir_all(dir).map_err(io_error)?;
    let cards = repo.list(&CardFilter::default())?;
    for card in &cards {
        let short_id: String = card.id().chars().take(8).collect();
        let name = format!("{}-{}.md", slug(card.title()), short_id);
        fs::write(dir.join(name), markdown::card_to_markdown(card)).map_err(io_error)?;
    }
    Ok(cards.len())
}

/// Imports every `.md` and `.json` file directly inside `dir`. Files are not modified.
///
/// Markdown files are parsed with heuristics. JSON files must be backups; their cards are
/// added as new cards, not matched by id. Content that already exists is skipped.
pub fn import_folder<R: CardRepository>(repo: &mut R, dir: &Path) -> CoreResult<ImportReport> {
    let mut report = ImportReport::default();
    let mut cards = Vec::new();
    for path in list_files(dir, &["md", "json"])? {
        match read_file_cards(&path) {
            Ok(found) => cards.extend(found),
            Err(message) => report.failed.push(message),
        }
    }
    store_new(repo, cards, report)
}

fn read_file_cards(path: &Path) -> Result<Vec<Card>, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let text = fs::read_to_string(path).map_err(|e| format!("{name}: {e}"))?;
    let is_json = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("json"))
        .unwrap_or(false);
    if is_json {
        let backup = parse_backup(&text).map_err(|e| format!("{name}: {e}"))?;
        return Ok(backup.cards);
    }
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let card = markdown::parse_document(&text, &stem).map_err(|e| format!("{name}: {e}"))?;
    Ok(vec![card])
}

/// Stores cards whose content hash is not yet in the vault or in this batch.
fn store_new<R: CardRepository>(
    repo: &mut R,
    cards: Vec<Card>,
    mut report: ImportReport,
) -> CoreResult<ImportReport> {
    let mut seen: HashSet<String> = repo
        .list(&CardFilter::default())?
        .iter()
        .map(content_hash)
        .collect();
    let mut fresh = Vec::new();
    for card in cards {
        if seen.insert(content_hash(&card)) {
            fresh.push(card);
        } else {
            report.skipped += 1;
        }
    }
    report.imported += fresh.len();
    repo.upsert_all(&fresh)?;
    Ok(report)
}

/// Content hash used for duplicate detection. Ignores id, tags, and timestamps.
pub fn content_hash(card: &Card) -> String {
    heuristics::fingerprint(&content_key(card))
}

fn content_key(card: &Card) -> String {
    let mut key = format!(
        "{}\n{}\n{}",
        card.kind().as_str(),
        card.title().trim(),
        card.description().trim()
    );
    match card {
        Card::Code(c) => key.push_str(&format!("\n{}\n{}", c.language.trim(), c.code.trim())),
        Card::Command(c) => key.push_str(&format!("\n{}\n{}", c.shell.trim(), c.command.trim())),
        Card::Error(c) => key.push_str(&format!("\n{}\n{}", c.error_text.trim(), c.solution.trim())),
        Card::Doc(c) => key.push_str(&format!("\n{}\n{}", c.url.trim(), c.notes.trim())),
        Card::Checklist(c) => {
            for item in &c.items {
                key.push_str(&format!("\n[{}]{}", item.done, item.text.trim()));
            }
        }
    }
    key
}

fn list_files(dir: &Path, extensions: &[&str]) -> CoreResult<Vec<PathBuf>> {
    let entries = fs::read_dir(dir).map_err(io_error)?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| extensions.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    Ok(files)
}

/// File name stem for a card, lowercase ASCII with dashes.
fn slug(title: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let out: String = out.trim_end_matches('-').chars().take(60).collect();
    if out.is_empty() {
        "card".to_string()
    } else {
        out
    }
}

fn io_error(err: std::io::Error) -> CoreError {
    CoreError::Storage(err.to_string())
}
