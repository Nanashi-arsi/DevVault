# Dev Vault — Agent State

## Phase
Phase 0 — Tauri 2 skeleton complete (no features). Awaiting user confirmation.

## Last commit
Phase 0: Dev Vault Tauri skeleton (pending push at time of writing).

## Known facts
- Stack: Rust workspace (crates/core, src-tauri) + Vanilla TS/CSS UI (ui/, Vite).
- Core: domain types, repository traits, use-case stubs, Markdown stubs.
- Tauri 2 backend: app_info + health_check commands, in-memory SQLite stub (rusqlite bundled).
- Capability "default": core:default only. No network/http plugins. No AI/ML deps.
- UI: dark theme (#0F1115 / #161A20 / #4F9CF9 / #E6EAF0), 220px sidebar, "Dev Vault" empty state.
- `npm run build` in ui/ passes (tsc + vite).
- Rust/cargo NOT installed in sandbox; Rust code verified by static review only.
- Icons are placeholders; icon.icns is a PNG copy (regenerate with `cargo tauri icon` on macOS).

## Open questions
- Cargo.lock not generated (no cargo in sandbox); generate on first `cargo check`.
- Confirm Phase 1 scope before any domain/DB/UI feature work.

## Next step
Run `cargo check` / `cargo tauri dev` on a machine with Rust; then await confirmation for Phase 1.
