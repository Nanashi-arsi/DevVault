# Dev Vault — Agent State

## Phase
Phase 3 — Commands, Errors, Docs, Checklists, Tags, Home sections. Awaiting review.

## Last commit
Phase 3: Commands, Errors, Docs, Checklists, Tags, Home sections (on top of e2a1808).

## Known facts
- Backend unchanged: generic commands take the Card enum and filter by kind, so all five kinds work.
- UI kind registry (ui/src/kinds.ts) defines label, fields, summary, badge, details, and actions per kind.
- Shared list (kind-section.ts), form (card-form.ts), and detail (card-detail.ts) serve every kind.
- Home: counts per kind (one listCards call) and 8 recent cards. Tags: counts computed in the UI from cards.
- Checklist: items edited one per line; ticking a box saves immediately via update_card.
- Nav gained a "Commands" item. Databases, Ideas, Settings, Language remain empty states.
- `npm run build` passes (strict tsc + Vite). Cargo not available: Rust side not compiled here.

## Open questions
- Confirm the added "Commands" nav item (sidebar spec listed Ideas, not Commands).
- Tag counts are computed client-side; add a core query if vaults grow large.
- Commit hook appends a bot Co-authored-by trailer; decide whether to remove it.

## Next step
Run `cargo tauri dev` for a visual pass across sections; then confirm Phase 4 scope.
