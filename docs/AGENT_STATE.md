# Dev Vault — Agent State

## Phase
Phase 4 — Markdown/JSON import-export, inbox, auto-tags. Awaiting review.

## Known facts
- JSON backup v1: import validates all cards, then upserts by id in one transaction.
- Markdown folder export; folder import of .md/.json, deduplicated by content hash.
- Heuristics: shell fence or `$` line → command; error signal → error; fence → code; checklist; URL → doc.
- Auto-tags (language and keywords) only when frontmatter has no tags. User tags are kept.
- Inbox: app data `inbox` unless changed. Settings in `settings.json`. Optional startup scan.
- DB schema unchanged (user_version 1). Added Tauri dialog plugin.
- `npm run build` passes. Cargo unavailable: Rust not compiled or tested.

## Open questions
- No i18n layer yet; Settings uses English. Move inbox files to a done folder?

## Next step
Run `cargo test` and `cargo tauri dev` on Windows; import a real folder; re-scan inbox.
