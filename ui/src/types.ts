/** Card kinds known to the backend. Only "code" is wired in this phase. */
export type CardKind = "code" | "command" | "error" | "doc" | "checklist";

/** Mirrors the Rust `CodeCard` serialized with `kind: "code"`. */
export interface CodeCard {
  kind: "code";
  id: string;
  title: string;
  description: string;
  language: string;
  code: string;
  tags: string[];
  created_at: string;
  updated_at: string;
}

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
