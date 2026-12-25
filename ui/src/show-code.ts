import { el, languageBadge, openModal } from "./dom";
import { t } from "./i18n";
import type { CodeCard } from "./types";

const COPY_FEEDBACK_MS = 1500;


// Static icon markup only; no user data is interpolated here.
const COPY_ICON_SVG =
  '<svg class="icon-copy" viewBox="0 0 24 24"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>';
const CHECK_ICON_SVG = '<svg class="icon-check" viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>';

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

  const copyLabel = el("span", { text: t("action.copy") });
  const copyIcons = el("span", { className: "icon-swap t-icon-swap", attrs: { "aria-hidden": "true" } });
  copyIcons.innerHTML = COPY_ICON_SVG + CHECK_ICON_SVG;
  const copyButton = el("button", { className: "btn primary copy-button", attrs: { type: "button" } }, [copyIcons, copyLabel]);
  const setCopyState = (state: "idle" | "done" | "failed"): void => {
    copyIcons.dataset.state = state;
    copyLabel.textContent = state === "done" ? t("action.copied") : state === "failed" ? t("action.copyFailed") : t("action.copy");
  };
  copyButton.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(source);
      setCopyState("done");
    } catch {
      setCopyState("failed");
    }
    window.setTimeout(() => setCopyState("idle"), COPY_FEEDBACK_MS);
  });

  const closeButton = el("button", { className: "btn ghost", text: t("action.close"), attrs: { type: "button" } });
  closeButton.addEventListener("click", () => modal.close());

  modal.body.append(
    el("div", { className: "code-toolbar" }, [languageBadge(card.language), copyButton, closeButton]),
    el("div", { className: "code-frame" }, [numbers, code]),
  );
}
