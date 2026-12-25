//! Use cases over the repositories: validation, normalization, and timestamps.

use uuid::Uuid;

use crate::domain::{Card, CardFilter, CardKind, Tag, Timestamp, current_timestamp};
use crate::error::{CoreError, CoreResult};
use crate::repositories::{CardRepository, TagRepository};

/// Mutable view of the fields every card kind shares.
struct Base<'a> {
    id: &'a mut String,
    title: &'a mut String,
    description: &'a mut String,
    tags: &'a mut Vec<String>,
    created_at: &'a mut Timestamp,
    updated_at: &'a mut Timestamp,
}

fn base_mut(card: &mut Card) -> Base<'_> {
    match card {
        Card::Code(c) => Base {
            id: &mut c.id,
            title: &mut c.title,
            description: &mut c.description,
            tags: &mut c.tags,
            created_at: &mut c.created_at,
            updated_at: &mut c.updated_at,
        },
        Card::Command(c) => Base {
            id: &mut c.id,
            title: &mut c.title,
            description: &mut c.description,
            tags: &mut c.tags,
            created_at: &mut c.created_at,
            updated_at: &mut c.updated_at,
        },
        Card::Error(c) => Base {
            id: &mut c.id,
            title: &mut c.title,
            description: &mut c.description,
            tags: &mut c.tags,
            created_at: &mut c.created_at,
            updated_at: &mut c.updated_at,
        },
        Card::Doc(c) => Base {
            id: &mut c.id,
            title: &mut c.title,
            description: &mut c.description,
            tags: &mut c.tags,
            created_at: &mut c.created_at,
            updated_at: &mut c.updated_at,
        },
        Card::Checklist(c) => Base {
            id: &mut c.id,
            title: &mut c.title,
            description: &mut c.description,
            tags: &mut c.tags,
            created_at: &mut c.created_at,
            updated_at: &mut c.updated_at,
        },
    }
}

/// Trims text, normalizes tags, and validates checklist items. Timestamps are left untouched.
pub fn normalize_card(card: &mut Card) -> CoreResult<()> {
    {
        let b = base_mut(card);
        let title = b.title.trim().to_string();
        if title.is_empty() {
            return Err(CoreError::Validation("title must not be empty".into()));
        }
        *b.title = title;
        *b.description = b.description.trim().to_string();
        let tags = normalize_tags(&*b.tags);
        *b.tags = tags;
    }
    if let Card::Checklist(list) = card {
        for (index, item) in list.items.iter_mut().enumerate() {
            item.text = item.text.trim().to_string();
            if item.text.is_empty() {
                return Err(CoreError::Validation(
                    "checklist item text must not be empty".into(),
                ));
            }
            if item.id.is_empty() {
                item.id = Uuid::new_v4().to_string();
            }
            item.position = index as i64;
        }
    }
    Ok(())
}

/// Normalizes a card and stamps `updated_at`.
fn prepare(card: &mut Card, now: Timestamp) -> CoreResult<()> {
    normalize_card(card)?;
    *base_mut(card).updated_at = now;
    Ok(())
}

/// Lowercases, trims, drops empty names, and removes duplicates while keeping order.
fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        let name = tag.trim().to_lowercase();
        if !name.is_empty() && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// Creates a card with a fresh id and timestamps.
pub fn create_card<R: CardRepository>(repo: &mut R, mut card: Card) -> CoreResult<Card> {
    let now = current_timestamp();
    {
        let b = base_mut(&mut card);
        *b.id = Uuid::new_v4().to_string();
        *b.created_at = now;
    }
    prepare(&mut card, now)?;
    repo.insert(&card)?;
    Ok(card)
}

/// Updates an existing card. Keeps its id and `created_at`.
pub fn update_card<R: CardRepository>(repo: &mut R, mut card: Card) -> CoreResult<Card> {
    let existing = repo
        .get(card.kind(), card.id())?
        .ok_or_else(|| CoreError::NotFound(format!("card {}", card.id())))?;
    *base_mut(&mut card).created_at = existing.created_at();
    prepare(&mut card, current_timestamp())?;
    repo.update(&card)?;
    Ok(card)
}

pub fn get_card<R: CardRepository>(repo: &R, kind: CardKind, id: &str) -> CoreResult<Option<Card>> {
    repo.get(kind, id)
}

pub fn delete_card<R: CardRepository>(repo: &mut R, kind: CardKind, id: &str) -> CoreResult<()> {
    repo.delete(kind, id)
}

/// Lists cards. Blank text and tag filters are treated as absent.
pub fn list_cards<R: CardRepository>(repo: &R, filter: CardFilter) -> CoreResult<Vec<Card>> {
    let filter = CardFilter {
        kind: filter.kind,
        text: filter
            .text
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty()),
        tag: filter
            .tag
            .map(|t| t.trim().to_lowercase())
            .filter(|t| !t.is_empty()),
    };
    repo.list(&filter)
}

pub fn search_cards<R: CardRepository>(repo: &R, text: &str) -> CoreResult<Vec<Card>> {
    list_cards(
        repo,
        CardFilter {
            text: Some(text.to_string()),
            ..Default::default()
        },
    )
}

pub fn list_tags<R: TagRepository>(repo: &R) -> CoreResult<Vec<Tag>> {
    repo.list_tags()
}
