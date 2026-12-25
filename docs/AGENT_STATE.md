# Dev Vault — Agent State

## Phase
Phase 6 — SQLCipher option, icon/branding, release build. Awaiting review.

## Known facts
- Encryption: cargo feature `sqlcipher` (core and src-tauri). Default build is plain SQLite; data opens unchanged.
- Enable from Settings: backup acknowledgement, passphrase ≥ 8 chars, card-count check, plain copy kept as devvault.plain-backup.db.
- Encrypted DB starts locked; lock screen asks for the passphrase. Passphrase is never stored; no keychain.
- Icon: `src-tauri/icons/source/icon-1024.png` (dark #0F1115, accent #4F9CF9 code-ring motif). Desktop set regenerated.
- Bundle: version 0.1.0, identifier com.devvault.app, targets "all" (MSI and NSIS on Windows). README has steps.
- `npm run build` passes. Cargo unavailable: Rust, `cargo tauri build`, and SQLCipher not compiled here.

## Open questions
- Verify `rusqlite` feature `bundled-sqlcipher-vendored-openssl` name and Windows build (needs Perl).
- Decrypt-to-plain option not implemented; no tray icon; About lives in Settings.

## Next step
Run `cargo test`, `cargo tauri build`, and `cargo tauri build --features sqlcipher` on Windows.
