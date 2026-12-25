# Dev Vault — Agent State

## Phase
Phase 5 — RU/EN i18n, global search, hotkeys, settings. Awaiting review.

## Known facts
- i18n: `ui/src/i18n.ts` holds EN and RU dictionaries (typed keys, `{name}` placeholders, no plurals).
- Language saved as `language` in settings.json (default "en"). Switch applies at once and re-renders the view.
- Global search: top bar, Ctrl+K. Matches title, description, code, and tags across all kinds. Enter opens detail.
- Hotkeys: Ctrl+K search, Ctrl+N new card in the open section, Ctrl+S save in a form, Esc closes.
- The "Language" nav item was removed; the language switch lives in Settings.
- Theme: dark only. No theme switch added yet.
- DB schema unchanged. `npm run build` passes. Cargo unavailable: Rust not compiled.

## Open questions
- Core error messages (import failures) are still English; they are not translated.
- Add a compact density option?

## Next step
`cargo test` and `cargo tauri dev` on Windows; check RU layout widths and search keyboard flow.
