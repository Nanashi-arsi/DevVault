import { invoke } from "@tauri-apps/api/core";
import type { CardFilter, CardKind, CodeCard, Tag } from "./types";

/** Lists cards matching the filter, most recently updated first. */
export function listCards(filter: CardFilter = {}): Promise<CodeCard[]> {
  return invoke<CodeCard[]>("list_cards", { filter });
}

/** Full-text search across all card kinds. */
export function searchCards(text: string): Promise<CodeCard[]> {
  return invoke<CodeCard[]>("search_cards", { text });
}

export function getCard(kind: CardKind, id: string): Promise<CodeCard | null> {
  return invoke<CodeCard | null>("get_card", { kind, id });
}

/** Creates a card. The backend assigns the id and timestamps. */
export function createCard(card: CodeCard): Promise<CodeCard> {
  return invoke<CodeCard>("create_card", { card });
}

export function updateCard(card: CodeCard): Promise<CodeCard> {
  return invoke<CodeCard>("update_card", { card });
}

export function deleteCard(kind: CardKind, id: string): Promise<void> {
  return invoke<void>("delete_card", { kind, id });
}

export function listTags(): Promise<Tag[]> {
  return invoke<Tag[]>("list_tags");
}
