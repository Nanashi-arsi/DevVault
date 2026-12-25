# Dev Vault — Agent State

## Phase
Phase 6 complete. In-app Reduce motion setting added. Awaiting review.

## Known facts
- SQLCipher is an opt-in cargo feature; plain SQLite is the default and data opens unchanged.
- Encrypted DB starts locked (passphrase, no keychain).
- Settings ends with About: name, version, description, "By Nanashi-Arsi".
- Reduce motion: `reduce_motion: Option<bool>` in settings.json (None = system). `set_reduce_motion` command.
- `html[data-motion]` overrides the system query; `ui/src/motion.ts` sets it at startup and on toggle.
- Motion: modal, toast-style status, switch checkboxes, copy icon swap, page fade, card hover.
- Motion tokens in styles.css :root. No `transition: all`.
- Fonts: Inter (UI), JetBrains Mono (code). Body 13/14px; headings 14/18/24px.
- `npm run build` and `tsc --noEmit` pass. Cargo unavailable: Rust not compiled.

## Open questions
- No reset to system default from the UI once the toggle is used.
- Card resize not applied: no card changes size at runtime.
- Verify sqlcipher feature, Reduce motion in Rust, and Windows bundle with Rust installed.

## Next step
Run cargo test and cargo tauri build (with and without sqlcipher) on Windows; check UI in tauri dev.
