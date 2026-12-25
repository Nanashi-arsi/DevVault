# Dev Vault — Agent State

## Phase
Phase 1 — domain, SQLite schema, repositories, use cases, commands, tests. Awaiting review.

## Last commit
Phase 1: Dev Vault domain, SQLite schema, repositories, commands (on top of 6ae8a37 Phase 0 skeleton).

## Known facts
- Card model: enum Card { Code, Command, Error, Doc, Checklist } with per-kind structs; Checklist owns items.
- Tags: normalized to lowercase/trimmed/deduped in use cases; stored globally in `tag` (NOCASE unique).
- card_tag is polymorphic (card_kind + card_id); AFTER DELETE triggers clean links per card table.
- Storage: rusqlite bundled, FK ON, WAL (file DBs), schema versioned via PRAGMA user_version (v1).
- Search: case-insensitive LIKE over text fields with escaped wildcards; checklist also searches items.
- Repository writes run in transactions; CHECK/FK/UNIQUE violations map to CoreError::Validation.
- Tauri commands: list/search/get/create/update/delete cards, list_tags. DB file in app_data_dir/devvault.db.
- Tests: crates/core/tests/{repository,use_cases}.rs against in-memory SQLite.
- Cargo/rustc NOT available in sandbox: Phase 1 verified by static review only (brace balance, symbol grep).

## Open questions
- Run `cargo test -p dev-vault-core` and `cargo check` on a machine with Rust; commit Cargo.lock.
- Markdown import/export and inbox import are not in Phase 1.

## Next step
Compile and run tests locally; fix any compile errors; then confirm Phase 2 scope (UI wiring).
