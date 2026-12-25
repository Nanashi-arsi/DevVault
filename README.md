# Dev Vault

Dev Vault is an offline, local-first developer second brain. Keep code snippets, shell commands, error fixes, documentation links, and checklists in one place. Everything stays on your machine: no accounts, no cloud, no network access.

## Features

- Cards in five kinds: Code, Commands, Errors, Docs, Checklists. Tags on every card.
- Global search (Ctrl+K) across all kinds, titles, descriptions, code, and tags.
- Hotkeys: Ctrl+K search, Ctrl+N new card, Ctrl+S save in forms, Esc close.
- Interface in English and Russian. Switch in Settings.
- Backup and restore: export all cards to JSON (format version 1), import JSON, export and import Markdown folders.
- Inbox folder: drop `.md` or `.json` files, then scan. Duplicates are skipped by content.
- Auto-tags on import from language and keywords. Your own tags are kept.
- Optional encryption of the database with SQLCipher (see below).

## Requirements

- Node.js 20 or newer and npm.
- Rust stable (1.77 or newer) with `cargo`.
- Tauri prerequisites for your OS: <https://v2.tauri.app/start/prerequisites/>.
  - Windows: Microsoft C++ Build Tools and WebView2 (preinstalled on Windows 11).
  - macOS: Xcode command line tools. Linux: WebKitGTK and build packages.
- Tauri CLI: `cargo install tauri-cli --version "^2" --locked`.

## Build and run

```bash
cd ui && npm install && cd ..        # frontend dependencies
cargo tauri dev                      # run the desktop app with hot reload
cargo tauri build                    # release bundles
```

Release bundles are written to `target/release/bundle/`. On Windows the default targets produce an MSI and an NSIS installer.

## Tests

```bash
cargo test -p dev-vault-core         # repository, use case, and transfer tests
cd ui && npm run build               # strict TypeScript check and production bundle
```

## Encrypted database (SQLCipher, optional)

Plain SQLite is the default, so existing data opens unchanged. To enable encryption:

1. Build with the feature: `cargo tauri build --features sqlcipher` (or `cargo tauri dev --features sqlcipher`). This needs a C compiler and Perl for the vendored OpenSSL.
2. Open Settings, export a JSON backup, tick the acknowledgement, and enter a passphrase of at least 8 characters.
3. The database is copied into an encrypted file, the card count is checked, and the plain file is kept as `devvault.plain-backup.db` in the app data folder. Delete it after you have checked the encrypted database.

Limitations:

- The passphrase is never stored and cannot be recovered. Lost passphrase means lost data, unless you have a JSON backup.
- The passphrase is typed at every start. OS keychain storage is not implemented.
- Encryption cannot be turned off from the app yet. Export a backup and import it into a new vault to decrypt.
- Encryption only protects the database file. Exports (JSON and Markdown) are plain text.
- The SQLCipher build path has not been compiled in this environment. Verify it on each platform.

## Data location

- Database and settings: the Tauri app data folder for `com.devvault.app` (`devvault.db`, `settings.json`).
- Inbox: `inbox` inside the app data folder, unless you choose another folder in Settings.

## Icons

The source is `src-tauri/icons/source/icon-1024.png`. To regenerate the set:

```bash
npx --yes @tauri-apps/cli@2 icon src-tauri/icons/source/icon-1024.png -o src-tauri/icons
```

Then keep only the desktop files listed in `bundle.icon` in `src-tauri/tauri.conf.json`.

## Project layout

- `crates/core`: domain types, SQLite storage, use cases, Markdown and JSON transfer.
- `src-tauri`: Tauri backend, commands, settings, encryption.
- `ui`: TypeScript frontend (no framework), i18n dictionaries in `ui/src/i18n.ts`.
