# Dev Vault — Agent State

## Phase
Phase 2 — Code cards UI wired to Tauri commands. Awaiting review.

## Last commit
Phase 2: Code cards UI wired to Tauri commands (on top of de7ffe4).

## Known facts
- UI: vanilla TS + CSS (ui/src), Vite build, `tsc` strict. `npm run build` passes.
- api.ts wraps list/search/get/create/update/delete card and list_tags via @tauri-apps/api invoke.
- Code section: card grid, debounced search, single-select tag filter, New/Edit, Detail, Show code.
- Search and tag filter go through list_cards (kind, text, tag in one call); search_cards is wrapped but unused.
- Fonts bundled locally (@fontsource-variable/inter, @fontsource/jetbrains-mono); no network fetches.
- All user text set via textContent. Delete uses a two-step inline confirm (no native dialog).
- Nav "Code" is the default view; other nav items show the Dev Vault empty state.
- Rust domain and DB schema unchanged in this phase.
- Cargo not available: Rust side not compiled in this sandbox.

## Open questions
- Danger colour (#E5484D) is outside the specified palette; confirm or adjust.
- Tag chips list all tags (including non-code kinds) until other sections exist.

## Next step
Run `cargo tauri dev` locally for a visual check; then confirm Phase 3 scope (command/error/doc/checklist UI).
