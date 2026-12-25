//! `CardRepository` implementation over SQLite.

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{named_params, params, Connection, OptionalExtension, Row, Transaction};
use uuid::Uuid;

use super::SqliteStore;
use crate::domain::{
    Card, CardFilter, CardKind, Checklist, ChecklistItem, CodeCard, CommandEntry, DocLink,
    ErrorSolution, Timestamp,
};
use crate::error::{CoreError, CoreResult};
use crate::repositories::CardRepository;

fn table(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Code => "code_card",
        CardKind::Command => "command_entry",
        CardKind::Error => "error_solution",
        CardKind::Doc => "doc_link",
        CardKind::Checklist => "checklist",
    }
}

fn columns(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Code => "id, title, description, language, code, created_at, updated_at",
        CardKind::Command => "id, title, description, command, shell, created_at, updated_at",
        CardKind::Error => "id, title, description, error_text, solution, created_at, updated_at",
        CardKind::Doc => "id, title, description, url, notes, created_at, updated_at",
        CardKind::Checklist => "id, title, description, created_at, updated_at",
    }
}

/// SQL predicate over the searchable columns. Uses the `:q` pattern parameter.
fn text_condition(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Code => {
            "title LIKE :q ESCAPE '\\' OR description LIKE :q ESCAPE '\\' \
             OR language LIKE :q ESCAPE '\\' OR code LIKE :q ESCAPE '\\'"
        }
        CardKind::Command => {
            "title LIKE :q ESCAPE '\\' OR description LIKE :q ESCAPE '\\' \
             OR command LIKE :q ESCAPE '\\' OR shell LIKE :q ESCAPE '\\'"
        }
        CardKind::Error => {
            "title LIKE :q ESCAPE '\\' OR description LIKE :q ESCAPE '\\' \
             OR error_text LIKE :q ESCAPE '\\' OR solution LIKE :q ESCAPE '\\'"
        }
        CardKind::Doc => {
            "title LIKE :q ESCAPE '\\' OR description LIKE :q ESCAPE '\\' \
             OR url LIKE :q ESCAPE '\\' OR notes LIKE :q ESCAPE '\\'"
        }
        CardKind::Checklist => {
            "title LIKE :q ESCAPE '\\' OR description LIKE :q ESCAPE '\\' \
             OR id IN (SELECT checklist_id FROM checklist_item WHERE text LIKE :q ESCAPE '\\')"
        }
    }
}

fn list_sql(kind: CardKind) -> String {
    format!(
        "SELECT {cols} FROM {table} \
         WHERE (:q IS NULL OR {text}) \
         AND (:tag IS NULL OR id IN (\
             SELECT ct.card_id FROM card_tag ct JOIN tag t ON t.id = ct.tag_id \
             WHERE ct.card_kind = '{kind}' AND t.name = :tag)) \
         ORDER BY updated_at DESC",
        cols = columns(kind),
        table = table(kind),
        text = text_condition(kind),
        kind = kind.as_str(),
    )
}

/// Escapes LIKE wildcards and wraps the text for a substring match.
fn like_pattern(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

fn fmt_ts(ts: &Timestamp) -> String {
    ts.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn read_ts(row: &Row<'_>, idx: usize) -> rusqlite::Result<Timestamp> {
    let raw: String = row.get(idx)?;
    DateTime::parse_from_rfc3339(&raw)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                idx,
                rusqlite::types::Type::Text,
                Box::new(e),
            )
        })
}

/// Builds a card without tags or checklist items. `hydrate` fills those in.
fn map_row(kind: CardKind, row: &Row<'_>) -> rusqlite::Result<Card> {
    let id: String = row.get(0)?;
    let title: String = row.get(1)?;
    let description: String = row.get(2)?;
    let card = match kind {
        CardKind::Code => Card::Code(CodeCard {
            id,
            title,
            description,
            language: row.get(3)?,
            code: row.get(4)?,
            tags: Vec::new(),
            created_at: read_ts(row, 5)?,
            updated_at: read_ts(row, 6)?,
        }),
        CardKind::Command => Card::Command(CommandEntry {
            id,
            title,
            description,
            command: row.get(3)?,
            shell: row.get(4)?,
            tags: Vec::new(),
            created_at: read_ts(row, 5)?,
            updated_at: read_ts(row, 6)?,
        }),
        CardKind::Error => Card::Error(ErrorSolution {
            id,
            title,
            description,
            error_text: row.get(3)?,
            solution: row.get(4)?,
            tags: Vec::new(),
            created_at: read_ts(row, 5)?,
            updated_at: read_ts(row, 6)?,
        }),
        CardKind::Doc => Card::Doc(DocLink {
            id,
            title,
            description,
            url: row.get(3)?,
            notes: row.get(4)?,
            tags: Vec::new(),
            created_at: read_ts(row, 5)?,
            updated_at: read_ts(row, 6)?,
        }),
        CardKind::Checklist => Card::Checklist(Checklist {
            id,
            title,
            description,
            items: Vec::new(),
            tags: Vec::new(),
            created_at: read_ts(row, 3)?,
            updated_at: read_ts(row, 4)?,
        }),
    };
    Ok(card)
}

fn load_tags(conn: &Connection, kind: CardKind, id: &str) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT t.name FROM card_tag ct JOIN tag t ON t.id = ct.tag_id \
         WHERE ct.card_kind = ?1 AND ct.card_id = ?2 ORDER BY t.name",
    )?;
    let rows = stmt.query_map(params![kind.as_str(), id], |row| row.get::<_, String>(0))?;
    let mut names = Vec::new();
    for row in rows {
        names.push(row?);
    }
    Ok(names)
}

fn load_items(conn: &Connection, checklist_id: &str) -> rusqlite::Result<Vec<ChecklistItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, position, text, done FROM checklist_item \
         WHERE checklist_id = ?1 ORDER BY position",
    )?;
    let rows = stmt.query_map(params![checklist_id], |row| {
        Ok(ChecklistItem {
            id: row.get(0)?,
            position: row.get(1)?,
            text: row.get(2)?,
            done: row.get::<_, i64>(3)? != 0,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn hydrate(conn: &Connection, card: &mut Card) -> rusqlite::Result<()> {
    let kind = card.kind();
    let id = card.id().to_string();
    *card.tags_mut() = load_tags(conn, kind, &id)?;
    if let Card::Checklist(list) = card {
        list.items = load_items(conn, &id)?;
    }
    Ok(())
}

fn insert_row(tx: &Transaction<'_>, card: &Card) -> rusqlite::Result<()> {
    match card {
        Card::Code(c) => {
            tx.execute(
                "INSERT INTO code_card (id, title, description, language, code, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![c.id, c.title, c.description, c.language, c.code, fmt_ts(&c.created_at), fmt_ts(&c.updated_at)],
            )?;
        }
        Card::Command(c) => {
            tx.execute(
                "INSERT INTO command_entry (id, title, description, command, shell, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![c.id, c.title, c.description, c.command, c.shell, fmt_ts(&c.created_at), fmt_ts(&c.updated_at)],
            )?;
        }
        Card::Error(c) => {
            tx.execute(
                "INSERT INTO error_solution (id, title, description, error_text, solution, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![c.id, c.title, c.description, c.error_text, c.solution, fmt_ts(&c.created_at), fmt_ts(&c.updated_at)],
            )?;
        }
        Card::Doc(c) => {
            tx.execute(
                "INSERT INTO doc_link (id, title, description, url, notes, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![c.id, c.title, c.description, c.url, c.notes, fmt_ts(&c.created_at), fmt_ts(&c.updated_at)],
            )?;
        }
        Card::Checklist(c) => {
            tx.execute(
                "INSERT INTO checklist (id, title, description, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![c.id, c.title, c.description, fmt_ts(&c.created_at), fmt_ts(&c.updated_at)],
            )?;
        }
    }
    Ok(())
}

/// Returns the number of rows updated. Zero means the card does not exist.
fn update_row(tx: &Transaction<'_>, card: &Card) -> rusqlite::Result<usize> {
    match card {
        Card::Code(c) => tx.execute(
            "UPDATE code_card SET title = ?2, description = ?3, language = ?4, code = ?5, updated_at = ?6 \
             WHERE id = ?1",
            params![c.id, c.title, c.description, c.language, c.code, fmt_ts(&c.updated_at)],
        ),
        Card::Command(c) => tx.execute(
            "UPDATE command_entry SET title = ?2, description = ?3, command = ?4, shell = ?5, updated_at = ?6 \
             WHERE id = ?1",
            params![c.id, c.title, c.description, c.command, c.shell, fmt_ts(&c.updated_at)],
        ),
        Card::Error(c) => tx.execute(
            "UPDATE error_solution SET title = ?2, description = ?3, error_text = ?4, solution = ?5, updated_at = ?6 \
             WHERE id = ?1",
            params![c.id, c.title, c.description, c.error_text, c.solution, fmt_ts(&c.updated_at)],
        ),
        Card::Doc(c) => tx.execute(
            "UPDATE doc_link SET title = ?2, description = ?3, url = ?4, notes = ?5, updated_at = ?6 \
             WHERE id = ?1",
            params![c.id, c.title, c.description, c.url, c.notes, fmt_ts(&c.updated_at)],
        ),
        Card::Checklist(c) => tx.execute(
            "UPDATE checklist SET title = ?2, description = ?3, updated_at = ?4 WHERE id = ?1",
            params![c.id, c.title, c.description, fmt_ts(&c.updated_at)],
        ),
    }
}

fn link_tag(tx: &Transaction<'_>, kind: CardKind, card_id: &str, name: &str) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO tag (id, name) VALUES (?1, ?2) ON CONFLICT(name) DO NOTHING",
        params![Uuid::new_v4().to_string(), name],
    )?;
    let tag_id: String = tx.query_row(
        "SELECT id FROM tag WHERE name = ?1",
        params![name],
        |row| row.get(0),
    )?;
    tx.execute(
        "INSERT OR IGNORE INTO card_tag (tag_id, card_kind, card_id) VALUES (?1, ?2, ?3)",
        params![tag_id, kind.as_str(), card_id],
    )?;
    Ok(())
}

/// Replaces tag links and checklist items for a card.
fn replace_children(tx: &Transaction<'_>, card: &Card) -> rusqlite::Result<()> {
    let kind = card.kind();
    tx.execute(
        "DELETE FROM card_tag WHERE card_kind = ?1 AND card_id = ?2",
        params![kind.as_str(), card.id()],
    )?;
    for name in card.tags() {
        link_tag(tx, kind, card.id(), name)?;
    }
    if let Card::Checklist(list) = card {
        tx.execute(
            "DELETE FROM checklist_item WHERE checklist_id = ?1",
            params![list.id],
        )?;
        for item in &list.items {
            tx.execute(
                "INSERT INTO checklist_item (id, checklist_id, position, text, done) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![item.id, list.id, item.position, item.text, item.done as i64],
            )?;
        }
    }
    Ok(())
}

impl CardRepository for SqliteStore {
    fn insert(&mut self, card: &Card) -> CoreResult<()> {
        let tx = self.conn.transaction()?;
        insert_row(&tx, card)?;
        replace_children(&tx, card)?;
        tx.commit()?;
        Ok(())
    }

    fn update(&mut self, card: &Card) -> CoreResult<()> {
        let tx = self.conn.transaction()?;
        if update_row(&tx, card)? == 0 {
            return Err(CoreError::NotFound(format!("card {}", card.id())));
        }
        replace_children(&tx, card)?;
        tx.commit()?;
        Ok(())
    }

    fn upsert_all(&mut self, cards: &[Card]) -> CoreResult<()> {
        let tx = self.conn.transaction()?;
        for card in cards {
            if update_row(&tx, card)? == 0 {
                insert_row(&tx, card)?;
            }
            replace_children(&tx, card)?;
        }
        tx.commit()?;
        Ok(())
    }

    fn delete(&mut self, kind: CardKind, id: &str) -> CoreResult<()> {
        let sql = format!("DELETE FROM {} WHERE id = ?1", table(kind));
        let removed = self.conn.execute(&sql, params![id])?;
        if removed == 0 {
            return Err(CoreError::NotFound(format!("{} {}", kind.as_str(), id)));
        }
        Ok(())
    }

    fn get(&self, kind: CardKind, id: &str) -> CoreResult<Option<Card>> {
        let sql = format!(
            "SELECT {} FROM {} WHERE id = ?1",
            columns(kind),
            table(kind)
        );
        let found = self
            .conn
            .query_row(&sql, params![id], |row| map_row(kind, row))
            .optional()?;
        match found {
            Some(mut card) => {
                hydrate(&self.conn, &mut card)?;
                Ok(Some(card))
            }
            None => Ok(None),
        }
    }

    fn list(&self, filter: &CardFilter) -> CoreResult<Vec<Card>> {
        let text = filter.text.as_deref().map(like_pattern);
        let tag = filter.tag.clone();
        let kinds: Vec<CardKind> = match filter.kind {
            Some(kind) => vec![kind],
            None => CardKind::ALL.to_vec(),
        };

        let mut cards = Vec::new();
        for kind in kinds {
            let sql = list_sql(kind);
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(
                named_params! { ":q": text, ":tag": tag },
                |row| map_row(kind, row),
            )?;
            for row in rows {
                let mut card = row?;
                hydrate(&self.conn, &mut card)?;
                cards.push(card);
            }
        }
        cards.sort_by(|a, b| b.updated_at().cmp(&a.updated_at()));
        Ok(cards)
    }
}
