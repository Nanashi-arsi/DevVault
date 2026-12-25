import { listCards, listTags, searchCards } from "./api";
import { el } from "./dom";
import { t } from "./i18n";
import { configFor } from "./kinds";
import type { AnyCard } from "./types";

const DEBOUNCE_MS = 150;
const MAX_RESULTS = 20;
const MAX_TAG_MATCHES = 5;
const BLUR_CLOSE_DELAY_MS = 150;

export interface GlobalSearch {
  focus(): void;
}

/**
 * Top search box. Matches all kinds by title, description, and code, plus cards that carry a
 * matching tag. Arrow keys move the highlight, Enter opens the highlighted card, Escape clears.
 */
export function mountGlobalSearch(
  input: HTMLInputElement,
  panel: HTMLElement,
  openCard: (card: AnyCard) => void,
): GlobalSearch {
  let results: AnyCard[] = [];
  let active = 0;
  let timer: number | undefined;
  let requestId = 0;

  function close(): void {
    panel.hidden = true;
    panel.replaceChildren();
    results = [];
  }

  function open(index: number): void {
    const card = results[index];
    if (!card) return;
    close();
    openCard(card);
  }

  function render(): void {
    panel.hidden = false;
    if (results.length === 0) {
      panel.replaceChildren(el("div", { className: "search-empty muted", text: t("search.empty") }));
      return;
    }
    panel.replaceChildren(
      ...results.map((card, index) => {
        const config = configFor(card.kind);
        const row = el(
          "button",
          {
            className: index === active ? "search-result active" : "search-result",
            attrs: { type: "button", role: "option", "aria-selected": String(index === active) },
          },
          [
            el("span", { className: "kind-label", text: config.label }),
            el("span", { className: "search-title", text: card.title }),
            el("span", { className: "search-desc muted", text: card.description || config.summary(card) }),
          ],
        );
        row.addEventListener("mousedown", (event) => {
          event.preventDefault();
          open(index);
        });
        return row;
      }),
    );
  }

  async function findCards(query: string): Promise<AnyCard[]> {
    const [byText, tags] = await Promise.all([searchCards(query), listTags()]);
    const tagNames = tags
      .map((tag) => tag.name)
      .filter((name) => name.includes(query.toLowerCase()))
      .slice(0, MAX_TAG_MATCHES);
    const byTag = await Promise.all(tagNames.map((name) => listCards({ tag: name })));

    const seen = new Set<string>();
    const merged: AnyCard[] = [];
    for (const card of ([] as AnyCard[]).concat(byText, ...byTag)) {
      const key = `${card.kind}:${card.id}`;
      if (!seen.has(key)) {
        seen.add(key);
        merged.push(card);
      }
    }
    return merged.slice(0, MAX_RESULTS);
  }

  async function runSearch(): Promise<void> {
    const query = input.value.trim();
    const id = ++requestId;
    if (query === "") {
      close();
      return;
    }
    try {
      const found = await findCards(query);
      if (id !== requestId) return;
      results = found;
      active = 0;
      render();
    } catch (error) {
      if (id !== requestId) return;
      results = [];
      panel.hidden = false;
      panel.replaceChildren(
        el("div", { className: "search-empty form-error", text: t("error.load", { error: String(error) }) }),
      );
    }
  }

  input.addEventListener("input", () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(() => void runSearch(), DEBOUNCE_MS);
  });

  input.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      if (results.length === 0) return;
      event.preventDefault();
      const step = event.key === "ArrowDown" ? 1 : -1;
      active = (active + step + results.length) % results.length;
      render();
    } else if (event.key === "Enter") {
      if (results.length === 0) return;
      event.preventDefault();
      open(active);
    } else if (event.key === "Escape") {
      event.preventDefault();
      input.value = "";
      close();
    }
  });

  input.addEventListener("blur", () => {
    window.setTimeout(close, BLUR_CLOSE_DELAY_MS);
  });

  return {
    focus(): void {
      input.focus();
      input.select();
    },
  };
}
