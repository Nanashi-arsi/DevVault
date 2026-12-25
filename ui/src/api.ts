import type { AppInfo, ImportReport, SecurityStatus, Settings } from "./types";
import { invoke } from "@tauri-apps/api/core";
import type { AnyCard, CardFilter, CardKind, Tag } from "./types";

/** Lists cards matching the filter, most recently updated first. */
export function listCards(filter: CardFilter = {}): Promise<AnyCard[]> {
  return invoke<AnyCard[]>("list_cards", { filter });
}

/** Full-text search across all card kinds. */
export function searchCards(text: string): Promise<AnyCard[]> {
  return invoke<AnyCard[]>("search_cards", { text });
}

export function getCard(kind: CardKind, id: string): Promise<AnyCard | null> {
  return invoke<AnyCard | null>("get_card", { kind, id });
}

/** Creates a card. The backend assigns the id and timestamps. */
export function createCard(card: AnyCard): Promise<AnyCard> {
  return invoke<AnyCard>("create_card", { card });
}

export function updateCard(card: AnyCard): Promise<AnyCard> {
  return invoke<AnyCard>("update_card", { card });
}

export function deleteCard(kind: CardKind, id: string): Promise<void> {
  return invoke<void>("delete_card", { kind, id });
}

export function listTags(): Promise<Tag[]> {
  return invoke<Tag[]>("list_tags");
}

/** Writes every card and tag to a JSON backup file (format version 1). */
export function exportJson(path: string): Promise<void> {
  return invoke<void>("export_json", { path });
}

/** Writes one Markdown file per card into the folder. Returns the file count. */
export function exportMarkdown(dir: string): Promise<number> {
  return invoke<number>("export_markdown", { dir });
}

/** Imports a JSON backup. Cards are appended or updated by id. */
export function importJson(path: string): Promise<ImportReport> {
  return invoke<ImportReport>("import_json", { path });
}

/** Imports every .md and .json file in a folder, skipping duplicates. */
export function importFolder(dir: string): Promise<ImportReport> {
  return invoke<ImportReport>("import_folder", { dir });
}

export function scanInbox(): Promise<ImportReport> {
  return invoke<ImportReport>("scan_inbox");
}

export function getSettings(): Promise<Settings> {
  return invoke<Settings>("get_settings");
}

/** Sets the inbox folder. Pass null to return to the default folder. */
export function setInboxPath(path: string | null): Promise<Settings> {
  return invoke<Settings>("set_inbox_path", { path });
}

export function setInboxAutoScan(enabled: boolean): Promise<Settings> {
  return invoke<Settings>("set_inbox_auto_scan", { enabled });
}

/** Saves the UI language ("en" or "ru") in settings.json. */
export function setLanguage(language: string): Promise<Settings> {
  return invoke<Settings>("set_language", { language });
}

/** Saves the in-app "Reduce motion" override. */
export function setReduceMotion(enabled: boolean): Promise<Settings> {
  return invoke<Settings>("set_reduce_motion", { enabled });
}

/** Application name, version, and platform. */
export function appInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

export function getSecurityStatus(): Promise<SecurityStatus> {
  return invoke<SecurityStatus>("get_security_status");
}

/** Opens an encrypted database. Rejects with "INVALID_PASSPHRASE" for a wrong passphrase. */
export function unlock(passphrase: string): Promise<void> {
  return invoke<void>("unlock", { passphrase });
}

/** Encrypts the database with SQLCipher. The plain copy is kept as a backup file. */
export function enableEncryption(passphrase: string): Promise<void> {
  return invoke<void>("enable_encryption", { passphrase });
}
