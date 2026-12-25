import { listCards } from "./api";
import { openCardDetail } from "./card-detail";
import { el } from "./dom";
import { t } from "./i18n";
import { cardTile } from "./kind-section";
import { configFor, KIND_ORDER } from "./kinds";
import type { AnyCard, CardKind } from "./types";

const RECENT_LIMIT = 8;

/** Home summary: card counts per kind and the most recently updated cards. */
export function mountHome(root: HTMLElement, navigate: (view: string) => void): void {
  const stats = el("div", { className: "stat-grid" });
  const recent = el("div", { className: "card-grid" });
  const status = el("p", { className: "form-error" });

  root.replaceChildren(
    el("header", { className: "section-header" }, [el("h1", { text: t("nav.home") })]),
    status,
    el("h2", { className: "section-subtitle", text: t("home.overview") }),
    stats,
    el("h2", { className: "section-subtitle", text: t("home.recent") }),
    recent,
  );

  const onOpen = (card: AnyCard): void => {
    openCardDetail(card, () => void refresh());
  };

  async function refresh(): Promise<void> {
    try {
      const cards = await listCards({});
      const counts = new Map<CardKind, number>();
      for (const card of cards) {
        counts.set(card.kind, (counts.get(card.kind) ?? 0) + 1);
      }

      stats.replaceChildren(
        ...KIND_ORDER.map((kind) => {
          const config = configFor(kind);
          const node = el("button", { className: "stat-tile", attrs: { type: "button" } }, [
            el("span", { className: "stat-count", text: String(counts.get(kind) ?? 0) }),
            el("span", { className: "muted", text: config.plural }),
          ]);
          node.addEventListener("click", () => navigate(config.view));
          return node;
        }),
      );

      recent.replaceChildren(
        ...(cards.length === 0
          ? [el("div", { className: "empty" }, [el("p", { text: t("home.empty") })])]
          : cards.slice(0, RECENT_LIMIT).map((card) => cardTile(card, onOpen, true))),
      );
      status.textContent = "";
    } catch (error) {
      status.textContent = t("error.load", { error: String(error) });
    }
  }

  void refresh();
}
