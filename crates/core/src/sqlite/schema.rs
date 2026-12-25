//! SQLite schema, version 1.
//!
//! `card_tag` links tags to cards of any kind, so it cannot use a foreign key
//! to each card table. AFTER DELETE triggers on each card table remove its links.

pub const SCHEMA_V1: &str = r#"
CREATE TABLE code_card (
    id          TEXT PRIMARY KEY NOT NULL,
    title       TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT NOT NULL DEFAULT '',
    language    TEXT NOT NULL DEFAULT '',
    code        TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE command_entry (
    id          TEXT PRIMARY KEY NOT NULL,
    title       TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT NOT NULL DEFAULT '',
    command     TEXT NOT NULL DEFAULT '',
    shell       TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE error_solution (
    id          TEXT PRIMARY KEY NOT NULL,
    title       TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT NOT NULL DEFAULT '',
    error_text  TEXT NOT NULL DEFAULT '',
    solution    TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE doc_link (
    id          TEXT PRIMARY KEY NOT NULL,
    title       TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT NOT NULL DEFAULT '',
    url         TEXT NOT NULL DEFAULT '',
    notes       TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE checklist (
    id          TEXT PRIMARY KEY NOT NULL,
    title       TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE checklist_item (
    id           TEXT PRIMARY KEY NOT NULL,
    checklist_id TEXT NOT NULL REFERENCES checklist(id) ON DELETE CASCADE,
    position     INTEGER NOT NULL,
    text         TEXT NOT NULL CHECK (length(trim(text)) > 0),
    done         INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1)),
    UNIQUE (checklist_id, position)
);

CREATE TABLE tag (
    id   TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(name)) > 0)
);

CREATE TABLE card_tag (
    tag_id    TEXT NOT NULL REFERENCES tag(id) ON DELETE CASCADE,
    card_kind TEXT NOT NULL CHECK (card_kind IN ('code', 'command', 'error', 'doc', 'checklist')),
    card_id   TEXT NOT NULL,
    PRIMARY KEY (tag_id, card_kind, card_id)
);

CREATE INDEX idx_card_tag_card ON card_tag (card_kind, card_id);

CREATE INDEX idx_code_card_updated ON code_card (updated_at);
CREATE INDEX idx_command_entry_updated ON command_entry (updated_at);
CREATE INDEX idx_error_solution_updated ON error_solution (updated_at);
CREATE INDEX idx_doc_link_updated ON doc_link (updated_at);
CREATE INDEX idx_checklist_updated ON checklist (updated_at);

CREATE TRIGGER code_card_delete_tags AFTER DELETE ON code_card
BEGIN
    DELETE FROM card_tag WHERE card_kind = 'code' AND card_id = OLD.id;
END;

CREATE TRIGGER command_entry_delete_tags AFTER DELETE ON command_entry
BEGIN
    DELETE FROM card_tag WHERE card_kind = 'command' AND card_id = OLD.id;
END;

CREATE TRIGGER error_solution_delete_tags AFTER DELETE ON error_solution
BEGIN
    DELETE FROM card_tag WHERE card_kind = 'error' AND card_id = OLD.id;
END;

CREATE TRIGGER doc_link_delete_tags AFTER DELETE ON doc_link
BEGIN
    DELETE FROM card_tag WHERE card_kind = 'doc' AND card_id = OLD.id;
END;

CREATE TRIGGER checklist_delete_tags AFTER DELETE ON checklist
BEGIN
    DELETE FROM card_tag WHERE card_kind = 'checklist' AND card_id = OLD.id;
END;
"#;
