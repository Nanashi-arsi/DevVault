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
