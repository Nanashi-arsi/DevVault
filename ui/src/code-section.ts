import { listCards, listTags } from "./api";
import { showCardDetail } from "./card-detail";
import { showCardForm } from "./card-form";
import { chipList, el, languageBadge } from "./dom";
import { formatDate } from "./format";
import type { CodeCard, Tag } from "./types";

const SEARCH_DEBOUNCE_MS = 150;

/** Renders the Code section into `root` and keeps it in sync with the backend. */
export function mountCodeSection(root: HTMLElement): void {
  let selectedTag: string | null = null;
  let searchTimer: number | undefined;

  const search = el("input", {
    className: "search",
    attrs: { type: "search", placeholder: "Search code cards", "aria-label": "Search code cards" },
  });
  const newButton = el("button", {
    className: "btn primary",
    text: "New card",
    attrs: { type: "button" },
  });
  const tagRow = el("div", { className: "chips filter-chips", attrs: { "aria-label": "Filter by tag" } });
  const status = el("p", { className: "form-error" });
  const grid = el("div", { className: "card-grid" });

  root.replaceChildren(
    el("header", { className: "section-header" }, [el("h1", { text: "Code" }), newButton]),
    el("div", { className: "toolbar" }, [search]),
    tagRow,
    status,
    grid,
  );

  async function refresh(): Promise<void> {
    try {
      const [cards, tags] = await Promise.all([
        listCards({
          kind: "code",
          text: search.value.trim() || undefined,
          tag: selectedTag ?? undefined,
        }),
        listTags(),
      ]);
      status.textContent = "";
      renderTags(tags);
      renderCards(cards);
    } catch (error) {
      status.textContent = `Could not load cards: ${String(error)}`;
    }
  }

  function renderTags(tags: Tag[]): void {
    const chip = (label: string, active: boolean, onSelect: () => void): HTMLElement => {
      const button = el("button", {
        className: active ? "chip chip-button active" : "chip chip-button",
        text: label,
        attrs: { type: "button", "aria-pressed": String(active) },
      });
      button.addEventListener("click", () => {
        onSelect();
        void refresh();
      });
      return button;
    };
    tagRow.replaceChildren(
      chip("All", selectedTag === null, () => {
        selectedTag = null;
      }),
      ...tags.map((tag) =>
        chip(tag.name, selectedTag === tag.name, () => {
          selectedTag = selectedTag === tag.name ? null : tag.name;
        }),
      ),
    );
  }

  function renderCards(cards: CodeCard[]): void {
    if (cards.length === 0) {
      const filtered = search.value.trim() !== "" || selectedTag !== null;
      grid.replaceChildren(
        el("div", { className: "empty" }, [
          el("p", {
            text: filtered ? "No cards match this search." : "No code cards yet. Create one to get started.",
          }),
        ]),
      );
      return;
    }
    grid.replaceChildren(...cards.map(tile));
  }

  function tile(card: CodeCard): HTMLElement {
    const open = (): void => {
      showCardDetail(card, () => void refresh());
    };
    const node = el(
      "article",
      { className: "card-tile", attrs: { role: "button", tabindex: "0" } },
      [
        el("div", { className: "tile-head" }, [
          el("h3", { className: "tile-title", text: card.title }),
          languageBadge(card.language),
        ]),
        el("p", { className: "tile-desc", text: card.description }),
        chipList(card.tags),
        el("time", { className: "muted tile-date", text: `Updated ${formatDate(card.updated_at)}` }),
      ],
    );
    node.addEventListener("click", open);
    node.addEventListener("keydown", (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        open();
      }
    });
    return node;
  }

  search.addEventListener("input", () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(() => void refresh(), SEARCH_DEBOUNCE_MS);
  });
  newButton.addEventListener("click", () => {
    showCardForm(null, () => void refresh());
  });

  void refresh();
}
