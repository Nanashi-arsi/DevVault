# Dev Vault — Agent State

## Phase
Phase 4 — Markdown/JSON import-export, inbox folder, auto-tags. Awaiting review.

## Last commit
Phase 4 commit (on top of c77f5ed).

## Known facts
- JSON backup v1 (`formatVersion: 1`): import validates everything, then upserts by id in one transaction.
- Markdown folder export/import (.md and .json); duplicates skipped by content hash (FNV-1a).
- Heuristics: shell fence or `$` line → command; error signal → error; other fence → code; checklist; URL → doc.
- Auto-tags (language and keywords) only when frontmatter has no tags. User tags are never rewritten.
- Inbox: app data `inbox` folder unless changed. Settings in `settings.json`. Optional startup scan. Files stay in place.
- DB schema unchanged (user_version 1). Added Tauri dialog plugin for pickers.
- `npm run build` passes. Cargo unavailable: Rust not compiled or tested.

## Open questions
- No i18n layer exists; Settings uses English strings for now.
- Should inbox files move to a done folder after import?

## Next step
`cargo test` and `cargo tauri dev` on Windows; import a real Markdown folder; re-scan inbox.
