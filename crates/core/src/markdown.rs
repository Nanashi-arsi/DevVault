//! Markdown documents: card serialization, frontmatter, and parsing.
//!
//! A card file has YAML-style frontmatter (`title`, `type`, `tags`, plus `language`, `shell`,
//! or `url` where relevant), then a description, then kind-specific fenced blocks and sections.

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::domain::{
    Card, CardKind, Checklist, ChecklistItem, CodeCard, CommandEntry, DocLink, ErrorSolution,
    current_timestamp,
};
use crate::error::CoreResult;
use crate::heuristics;
use crate::use_cases::normalize_card;

type Fields = BTreeMap<String, Vec<String>>;

/// A fenced code block. `start` and `end` are byte offsets covering the delimiters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fence {
    pub info: String,
    pub content: String,
    pub start: usize,
    pub end: usize,
}

/// Finds fenced blocks. A closing fence must use at least as many backticks as the opening one.
pub fn find_fences(body: &str) -> Vec<Fence> {
    let mut fences = Vec::new();
    let mut open: Option<(usize, usize, String, Vec<&str>)> = None;
    let mut offset = 0usize;
    for line in body.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let raw = line.trim_end_matches(|c: char| c == '\n' || c == '\r');
        let stripped = raw.trim_start();
        match open.take() {
            None => {
                let ticks = stripped.chars().take_while(|&c| c == '`').count();
                if ticks >= 3 {
                    let info = stripped[ticks..].trim().to_string();
                    open = Some((start, ticks, info, Vec::new()));
                }
            }
            Some((fence_start, ticks, info, mut lines)) => {
                let closing = stripped.trim_end();
                if closing.len() >= ticks && closing.chars().all(|c| c == '`') {
                    fences.push(Fence {
                        info,
                        content: lines.join("\n"),
                        start: fence_start,
                        end: offset,
                    });
                } else {
                    lines.push(raw);
                    open = Some((fence_start, ticks, info, lines));
                }
            }
        }
    }
    if let Some((fence_start, _, info, lines)) = open {
        fences.push(Fence {
            info,
            content: lines.join("\n"),
            start: fence_start,
            end: body.len(),
        });
    }
    fences
}

/// Text with fenced blocks removed.
fn strip_fences(text: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for fence in find_fences(text) {
        out.push_str(&text[last..fence.start]);
        last = fence.end;
    }
    out.push_str(&text[last..]);
    out
}

/// Prose only: no fences, no level-1 headings, trimmed.
fn prose(text: &str) -> String {
    strip_fences(text)
        .lines()
        .filter(|line| !line.starts_with("# "))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Parses a checklist line such as `- [ ] text` or `- [x] text`.
pub fn checklist_item(line: &str) -> Option<(bool, String)> {
    let rest = line.trim_start().strip_prefix("- ")?;
    let (done, text) = if let Some(text) = rest.strip_prefix("[ ]") {
        (false, text)
    } else if let Some(text) = rest.strip_prefix("[x]").or_else(|| rest.strip_prefix("[X]")) {
        (true, text)
    } else {
        return None;
    };
    let text = text.trim();
    (!text.is_empty()).then(|| (done, text.to_string()))
}

/// Serializes a card to a Markdown document with frontmatter.
pub fn card_to_markdown(card: &Card) -> String {
    let mut out = String::from("---\n");
    push_field(&mut out, "title", card.title());
    push_field(&mut out, "type", card.kind().as_str());
    match card {
        Card::Code(c) => push_field(&mut out, "language", &c.language),
        Card::Command(c) => push_field(&mut out, "shell", &c.shell),
        Card::Doc(c) => push_field(&mut out, "url", &c.url),
        Card::Error(_) | Card::Checklist(_) => {}
    }
    out.push_str("tags: ");
    out.push_str(&serde_json::to_string(card.tags()).unwrap_or_else(|_| "[]".to_string()));
    out.push_str("\n---\n\n");

    out.push_str(&format!("# {}\n\n", card.title().replace('\n', " ")));
    let description = card.description().trim();
    if !description.is_empty() {
        out.push_str(description);
        out.push_str("\n\n");
    }
    match card {
        Card::Code(c) => out.push_str(&fence_block(&c.language, &c.code)),
        Card::Command(c) => out.push_str(&fence_block(&c.shell, &c.command)),
        Card::Error(c) => {
            out.push_str("## Error\n\n");
            out.push_str(&fence_block("text", &c.error_text));
            out.push_str(&format!("## Solution\n\n{}\n", c.solution.trim()));
        }
        Card::Doc(c) => {
            if !c.notes.trim().is_empty() {
                out.push_str(&format!("## Notes\n\n{}\n", c.notes.trim()));
            }
        }
        Card::Checklist(c) => {
            for item in &c.items {
                let mark = if item.done { "x" } else { " " };
                out.push_str(&format!("- [{mark}] {}\n", item.text));
            }
        }
    }
    out
}

/// Parses a Markdown document into a new card with a fresh id and timestamps.
///
/// Frontmatter wins over heuristics. Untyped documents get a kind from `heuristics::detect_kind`
/// and tags from `heuristics::auto_tags` when the frontmatter has no tags.
pub fn parse_document(source: &str, fallback_title: &str) -> CoreResult<Card> {
    let text = source.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let (fields, body) = split_frontmatter(&text);
    let fences = find_fences(&body);
    let first_info = fences.first().map(|f| f.info.as_str());
    let fence_lang = first_info.map(heuristics::fence_language).unwrap_or_default();

    let kind = scalar(&fields, "type")
        .and_then(|value| parse_kind(&value))
        .unwrap_or_else(|| heuristics::detect_kind(&body, first_info));
    let title = scalar(&fields, "title")
        .or_else(|| first_heading(&body))
        .unwrap_or_else(|| fallback_title.trim().to_string());
    let language = scalar(&fields, "language").unwrap_or_else(|| {
        if fence_lang.is_empty() {
            "plaintext".to_string()
        } else {
            fence_lang.clone()
        }
    });
    let frontmatter_tags = fields.get("tags").cloned().unwrap_or_default();
    let tags = if frontmatter_tags.is_empty() {
        heuristics::auto_tags(&language, &body)
    } else {
        frontmatter_tags
    };

    let (head, sections) = split_sections(&body);
    let id = Uuid::new_v4().to_string();
    let now = current_timestamp();
    let first_fence = fences.first().map(|f| f.content.clone());

    let mut card = match kind {
        CardKind::Code => Card::Code(CodeCard {
            id,
            title,
            description: prose(&head),
            language,
            code: first_fence.unwrap_or_else(|| prose(&body)),
            tags,
            created_at: now,
            updated_at: now,
        }),
        CardKind::Command => {
            let shell = scalar(&fields, "shell").unwrap_or_else(|| {
                if heuristics::is_shell(&fence_lang) {
                    fence_lang.clone()
                } else {
                    "bash".to_string()
                }
            });
            let command = first_fence.unwrap_or_else(|| prose(&body));
            Card::Command(CommandEntry {
                id,
                title,
                description: prose(&head),
                command: strip_prompt(&command),
                shell,
                tags,
                created_at: now,
                updated_at: now,
            })
        }
        CardKind::Error => {
            let error_text = match section(&sections, "error") {
                Some(s) => fence_or_prose(&s.body),
                None => first_fence.unwrap_or_default(),
            };
            let solution = section(&sections, "solution")
                .map(|s| prose(&s.body))
                .unwrap_or_default();
            Card::Error(ErrorSolution {
                id,
                title,
                description: prose(&head),
                error_text,
                solution,
                tags,
                created_at: now,
                updated_at: now,
            })
        }
        CardKind::Doc => {
            let url = scalar(&fields, "url")
                .or_else(|| first_url(&body))
                .unwrap_or_default();
            let notes = section(&sections, "notes")
                .map(|s| prose(&s.body))
                .unwrap_or_default();
            Card::Doc(DocLink {
                id,
                title,
                description: prose(&head),
                url,
                notes,
                tags,
                created_at: now,
                updated_at: now,
            })
        }
        CardKind::Checklist => {
            let mut items = Vec::new();
            let mut other = Vec::new();
            let plain = strip_fences(&body);
            for line in plain.lines() {
                match checklist_item(line) {
                    Some((done, text)) => items.push(ChecklistItem {
                        id: String::new(),
                        position: items.len() as i64,
                        text,
                        done,
                    }),
                    None => other.push(line),
                }
            }
            Card::Checklist(Checklist {
                id,
                title,
                description: prose(&other.join("\n")),
                items,
                tags,
                created_at: now,
                updated_at: now,
            })
        }
    };
    normalize_card(&mut card)?;
    Ok(card)
}

fn push_field(out: &mut String, key: &str, value: &str) {
    let quoted = serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string());
    out.push_str(key);
    out.push_str(": ");
    out.push_str(&quoted);
    out.push('\n');
}

fn fence_block(info: &str, content: &str) -> String {
    let ticks = if content.contains("```") { "````" } else { "```" };
    format!(
        "{ticks}{info}\n{}\n{ticks}\n\n",
        content.trim_end_matches(|c: char| c == '\n' || c == '\r')
    )
}

fn fence_or_prose(body: &str) -> String {
    find_fences(body)
        .first()
        .map(|fence| fence.content.clone())
        .unwrap_or_else(|| prose(body))
}

fn strip_prompt(text: &str) -> String {
    text.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            trimmed
                .strip_prefix("$ ")
                .or_else(|| trimmed.strip_prefix("PS> "))
                .unwrap_or(trimmed)
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn first_heading(body: &str) -> Option<String> {
    strip_fences(body)
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
}

fn first_url(body: &str) -> Option<String> {
    strip_fences(body)
        .split_whitespace()
        .find(|token| token.starts_with("http://") || token.starts_with("https://"))
        .map(|token| {
            token
                .trim_end_matches(|c: char| ",.;)>\"'".contains(c))
                .to_string()
        })
}

fn parse_kind(value: &str) -> Option<CardKind> {
    match value.trim().to_lowercase().as_str() {
        "code" => Some(CardKind::Code),
        "command" => Some(CardKind::Command),
        "error" => Some(CardKind::Error),
        "doc" => Some(CardKind::Doc),
        "checklist" => Some(CardKind::Checklist),
        _ => None,
    }
}

fn scalar(fields: &Fields, key: &str) -> Option<String> {
    fields
        .get(key)
        .and_then(|values| values.first())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Splits frontmatter from the body. Supports `key: value`, `key: [a, b]`, and `- item` lists.
fn split_frontmatter(text: &str) -> (Fields, String) {
    let mut fields = Fields::new();
    let parts = text.strip_prefix("---\n").and_then(|rest| {
        rest.find("\n---").map(|end| {
            let after = &rest[end + 4..];
            (rest[..end].to_string(), after.strip_prefix('\n').unwrap_or(after).to_string())
        })
    });
    let Some((header, body)) = parts else {
        return (fields, text.to_string());
    };

    let mut current: Option<String> = None;
    for line in header.lines() {
        if let Some(item) = line.trim_start().strip_prefix("- ") {
            if let Some(key) = &current {
                fields.entry(key.clone()).or_default().push(unquote(item));
            }
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_string();
        let value = value.trim();
        current = None;
        if value.is_empty() {
            fields.entry(key.clone()).or_default();
            current = Some(key);
        } else if value.starts_with('[') {
            fields.insert(key, parse_flow_list(value));
        } else {
            fields.insert(key, vec![unquote(value)]);
        }
    }
    (fields, body)
}

fn parse_flow_list(value: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(value).unwrap_or_else(|_| {
        value
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(unquote)
            .filter(|item| !item.is_empty())
            .collect()
    })
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        serde_json::from_str::<String>(value)
            .unwrap_or_else(|_| value[1..value.len() - 1].to_string())
    } else if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
        value[1..value.len() - 1].to_string()
    } else {
        value.to_string()
    }
}

struct Section {
    heading: String,
    body: String,
}

/// Splits the body at level-2 headings. Lines inside fenced blocks never start a section.
fn split_sections(body: &str) -> (String, Vec<Section>) {
    let fences = find_fences(body);
    let mut head = String::new();
    let mut sections: Vec<Section> = Vec::new();
    let mut offset = 0usize;
    for line in body.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let in_fence = fences.iter().any(|f| f.start <= start && start < f.end);
        if !in_fence {
            if let Some(heading) = line.trim_end().strip_prefix("## ") {
                sections.push(Section {
                    heading: heading.trim().to_lowercase(),
                    body: String::new(),
                });
                continue;
            }
        }
        match sections.last_mut() {
            Some(section) => section.body.push_str(line),
            None => head.push_str(line),
        }
    }
    (head, sections)
}

fn section<'a>(sections: &'a [Section], heading: &str) -> Option<&'a Section> {
    sections.iter().find(|section| section.heading == heading)
}
