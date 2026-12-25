import { listCards, listTags } from "./api";
import { openCardDetail } from "./card-detail";
import { el } from "./dom";
import { t } from "./i18n";
import { cardTile } from "./kind-section";
import type { AnyCard } from "./types";

/** Tags view: every tag with its card count, and the cards behind the selected tag. */
export function mountTagsView(root: HTMLElement): void {
  let selected: string | null = null;

  const list = el("div", { className: "tag-list", attrs: { "aria-label": t("nav.tags") } });
  const resultsTitle = el("h2", { className: "section-subtitle" });
  const status = el("p", { className: "form-error" });
  const results = el("div", { className: "card-grid" });

  root.replaceChildren(
    el("header", { className: "section-header" }, [el("h1", { text: t("nav.tags") })]),
    el("div", { className: "tags-layout" }, [
      list,
      el("section", { className: "tag-results" }, [resultsTitle, status, results]),
    ]),
  );

  const onOpen = (card: AnyCard): void => {
    openCardDetail(card, () => void refresh());
  };

  async function refresh(): Promise<void> {
    try {
      const [tags, cards] = await Promise.all([listTags(), listCards({})]);
      const counts = new Map<string, number>();
      for (const card of cards) {
        for (const name of card.tags) {
          counts.set(name, (counts.get(name) ?? 0) + 1);
        }
      }

      const visible = tags.filter((tag) => (counts.get(tag.name) ?? 0) > 0);
      if (selected !== null && !counts.has(selected)) selected = null;

      list.replaceChildren(
        ...(visible.length === 0
          ? [el("p", { className: "muted", text: t("tags.none") })]
          : visible.map((tag) => {
              const active = tag.name === selected;
              const row = el(
                "button",
                {
                  className: active ? "tag-row active" : "tag-row",
                  attrs: { type: "button", "aria-pressed": String(active) },
                },
                [el("span", { text: tag.name }), el("span", { className: "muted", text: String(counts.get(tag.name)) })],
              );
              row.addEventListener("click", () => {
                selected = active ? null : tag.name;
                void refresh();
              });
              return row;
            })),
      );

      status.textContent = "";
      if (selected === null) {
        resultsTitle.textContent = "";
        results.replaceChildren(
          el("div", { className: "empty" }, [el("p", { text: t("tags.selectPrompt") })]),
        );
        return;
      }

      resultsTitle.textContent = `#${selected}`;
      const matches = await listCards({ tag: selected });
      results.replaceChildren(
        ...(matches.length === 0
          ? [el("div", { className: "empty" }, [el("p", { text: t("tags.noCards") })])]
          : matches.map((card) => cardTile(card, onOpen, true))),
      );
    } catch (error) {
      status.textContent = t("error.load", { error: String(error) });
    }
  }

  void refresh();
}
