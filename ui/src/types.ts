/** Card kinds known to the backend. */
export type CardKind = "code" | "command" | "error" | "doc" | "checklist";

interface CardBase {
  id: string;
  title: string;
  description: string;
  tags: string[];
  created_at: string;
  updated_at: string;
}

/** Mirrors the Rust `CodeCard`, serialized with `kind: "code"`. */
export interface CodeCard extends CardBase {
  kind: "code";
  language: string;
  code: string;
}

export interface CommandEntry extends CardBase {
  kind: "command";
  command: string;
  shell: string;
}

export interface ErrorSolution extends CardBase {
  kind: "error";
  error_text: string;
  solution: string;
}

export interface DocLink extends CardBase {
  kind: "doc";
  url: string;
  notes: string;
}

export interface ChecklistItem {
  id: string;
  position: number;
  text: string;
  done: boolean;
}

export interface Checklist extends CardBase {
  kind: "checklist";
  items: ChecklistItem[];
}

export type AnyCard = CodeCard | CommandEntry | ErrorSolution | DocLink | Checklist;

export type CardOf<K extends CardKind> = Extract<AnyCard, { kind: K }>;

/** Mirrors the Rust `Tag` struct. */
export interface Tag {
  id: string;
  name: string;
}

/** Mirrors the Rust `CardFilter` struct. Absent fields match everything. */
export interface CardFilter {
  kind?: CardKind;
  text?: string;
  tag?: string;
}

/** Mirrors the Rust `ImportReport` (camelCase). */
export interface ImportReport {
  imported: number;
  updated: number;
  skipped: number;
  failed: string[];
}

/** Mirrors the Rust `Settings` (camelCase). `inboxPath` is null for the default folder. */
export interface Settings {
  language: string;
  inboxPath: string | null;
  inboxAutoScan: boolean;
  /** Explicit in-app override; null follows the system setting. */
  reduceMotion: boolean | null;
}

/** Mirrors the Rust `AppInfo`. */
export interface AppInfo {
  name: string;
  version: string;
  platform: string;
}

/** Mirrors the Rust `SecurityStatus` (camelCase). */
export interface SecurityStatus {
  encrypted: boolean;
  unlocked: boolean;
  sqlcipherAvailable: boolean;
}
