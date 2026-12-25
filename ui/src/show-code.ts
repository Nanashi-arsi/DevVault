import { el, languageBadge, openModal } from "./dom";
import { t } from "./i18n";
import type { CodeCard } from "./types";

const COPY_FEEDBACK_MS = 1500;

/** Opens a read-only code viewer with line numbers and a copy button. */
export function showCode(card: CodeCard): void {
  const modal = openModal(card.title, { wide: true });

  const source = card.code.replace(/\r\n/g, "\n");
  const lineCount = Math.max(1, source.split("\n").length);
  const numbers = el(
    "div",
    { className: "line-numbers", attrs: { "aria-hidden": "true" } },
    Array.from({ length: lineCount }, (_, index) => el("div", { text: String(index + 1) })),
  );
  const code = el("pre", { className: "code-text" }, [el("code", { text: source })]);

  const copyButton = el("button", { className: "btn primary", text: t("action.copy"), attrs: { type: "button" } });
  copyButton.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(source);
      copyButton.textContent = t("action.copied");
    } catch {
      copyButton.textContent = t("action.copyFailed");
    }
    window.setTimeout(() => {
      copyButton.textContent = t("action.copy");
    }, COPY_FEEDBACK_MS);
  });

  const closeButton = el("button", { className: "btn ghost", text: t("action.close"), attrs: { type: "button" } });
  closeButton.addEventListener("click", () => modal.close());

  modal.body.append(
    el("div", { className: "code-toolbar" }, [languageBadge(card.language), copyButton, closeButton]),
    el("div", { className: "code-frame" }, [numbers, code]),
  );
}
