import { listCards, listTags } from "./api";
import { openCardDetail } from "./card-detail";
import { openCardForm } from "./card-form";
import { chipList, el } from "./dom";
import { t } from "./i18n";
import { formatDate } from "./format";
import { configFor } from "./kinds";
import type { AnyCard, CardKind, Tag } from "./types";

const SEARCH_DEBOUNCE_MS = 150;

/** A card tile used in every list. `showKind` adds the kind label for mixed lists. */
export function cardTile(card: AnyCard, onOpen: (card: AnyCard) => void, showKind = false): HTMLElement {
  const config = configFor(card.kind);
  const badgeText = config.badge(card);
  const node = el("article", { className: "card-tile", attrs: { role: "button", tabindex: "0" } }, [
    el("div", { className: "tile-head" }, [
      el("h3", { className: "tile-title", text: card.title }),
      badgeText ? el("span", { className: "badge", text: badgeText }) : null,
    ]),
    el("p", { className: "tile-desc", text: card.description || config.summary(card) }),
    chipList(card.tags),
    el("div", { className: "tile-foot" }, [
      showKind ? el("span", { className: "kind-label", text: config.label }) : null,
      el("time", { className: "muted tile-date", text: t("detail.updated", { date: formatDate(card.updated_at) }) }),
    ]),
  ]);
  const open = (): void => onOpen(card);
  node.addEventListener("click", open);
  node.addEventListener("keydown", (event) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      open();
    }
  });
  return node;
}

/** Renders a list section for one kind: search, tag filter, grid, and a New button. */
export function mountKindSection(root: HTMLElement, kind: CardKind): void {
  const config = configFor(kind);
  let selectedTag: string | null = null;
  let searchTimer: number | undefined;

  const search = el("input", {
    className: "search",
    attrs: {
      type: "search",
      placeholder: t("list.search", { name: config.plural.toLowerCase() }),
      "aria-label": t("list.search", { name: config.plural.toLowerCase() }),
    },
  });
  const newButton = el("button", {
    className: "btn primary",
    text: t("action.new"),
    attrs: { type: "button" },
  });
  newButton.dataset.action = "new-card";
  const tagRow = el("div", { className: "chips filter-chips", attrs: { "aria-label": t("list.filterLabel") } });
  const status = el("p", { className: "form-error" });
  const grid = el("div", { className: "card-grid" });

  root.replaceChildren(
    el("header", { className: "section-header" }, [el("h1", { text: config.plural }), newButton]),
    el("div", { className: "toolbar" }, [search]),
    tagRow,
    status,
    grid,
  );

  const onOpen = (card: AnyCard): void => {
    openCardDetail(card, () => void refresh());
  };

  async function refresh(): Promise<void> {
    try {
      const [cards, tags] = await Promise.all([
        listCards({
          kind,
          text: search.value.trim() || undefined,
          tag: selectedTag ?? undefined,
        }),
        listTags(),
      ]);
      status.textContent = "";
      renderTags(tags);
      renderCards(cards);
    } catch (error) {
      status.textContent = t("error.load", { error: String(error) });
    }
  }

  function renderTags(tags: Tag[]): void {
    const chip = (label: string, active: boolean, onSelect: () => void): HTMLElement => {
      const node = el("button", {
        className: active ? "chip chip-button active" : "chip chip-button",
        text: label,
        attrs: { type: "button", "aria-pressed": String(active) },
      });
      node.addEventListener("click", () => {
        onSelect();
        void refresh();
      });
      return node;
    };
    tagRow.replaceChildren(
      chip(t("list.all"), selectedTag === null, () => {
        selectedTag = null;
      }),
      ...tags.map((tag) =>
        chip(tag.name, selectedTag === tag.name, () => {
          selectedTag = selectedTag === tag.name ? null : tag.name;
        }),
      ),
    );
  }

  function renderCards(cards: AnyCard[]): void {
    if (cards.length === 0) {
      const filtered = search.value.trim() !== "" || selectedTag !== null;
      grid.replaceChildren(
        el("div", { className: "empty" }, [
          el("p", {
            text: filtered
              ? t("list.emptyFiltered")
              : t("list.empty"),
          }),
        ]),
      );
      return;
    }
    grid.replaceChildren(...cards.map((card) => cardTile(card, onOpen)));
  }

  search.addEventListener("input", () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(() => void refresh(), SEARCH_DEBOUNCE_MS);
  });
  newButton.addEventListener("click", () => {
    openCardForm(kind, null, () => void refresh());
  });

  void refresh();
}
