/** Small DOM helpers. All user text is set through `textContent`, never `innerHTML`. */

import { t } from "./i18n";

type Child = Node | string | null | undefined | false;

interface ElOptions {
  className?: string;
  text?: string;
  attrs?: Record<string, string>;
}

export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  options: ElOptions = {},
  children: Child[] = [],
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (options.className) node.className = options.className;
  if (options.text !== undefined) node.textContent = options.text;
  for (const [name, value] of Object.entries(options.attrs ?? {})) {
    node.setAttribute(name, value);
  }
  for (const child of children) {
    if (child) node.append(child);
  }
  return node;
}

export function button(text: string, className: string, onClick: () => void): HTMLButtonElement {
  const node = el("button", { className, text, attrs: { type: "button" } });
  node.addEventListener("click", onClick);
  return node;
}

export function field(label: string, control: HTMLElement): HTMLElement {
  return el("label", { className: "field" }, [el("span", { className: "field-label", text: label }), control]);
}

export function labelBlock(label: string, content: HTMLElement): HTMLElement {
  return el("div", { className: "detail-section" }, [el("span", { className: "field-label", text: label }), content]);
}

export function codeBlock(text: string): HTMLElement {
  return el("pre", { className: "code-block" }, [el("code", { text })]);
}

export function chipList(tags: string[]): HTMLElement {
  return el(
    "div",
    { className: "chips" },
    tags.map((name) => el("span", { className: "chip", text: name })),
  );
}

export function languageBadge(language: string): HTMLElement {
  return el("span", { className: "badge", text: language || "plaintext" });
}

// Stack of close handlers for open modals. Escape closes the top-most one.
const modalStack: Array<() => void> = [];

const MODAL_CLOSE_MS = 150;

function prefersReducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && modalStack.length > 0) {
    modalStack[modalStack.length - 1]();
  }
});

export interface ModalHandle {
  body: HTMLElement;
  close: () => void;
}

export function openModal(title: string, options: { wide?: boolean } = {}): ModalHandle {
  const body = el("div", { className: "modal-body" });
  const closeButton = el("button", {
    className: "btn ghost",
    text: t("action.close"),
    attrs: { type: "button" },
  });
  const header = el("header", { className: "modal-header" }, [el("h2", { text: title }), closeButton]);
  const dialog = el(
    "div",
    {
      className: options.wide ? "modal modal-wide t-modal" : "modal t-modal",
      attrs: { role: "dialog", "aria-modal": "true" },
    },
    [header, body],
  );
  const overlay = el("div", { className: "modal-overlay t-overlay" }, [dialog]);

  let closed = false;
  const close = (): void => {
    if (closed) return;
    closed = true;
    const index = modalStack.indexOf(close);
    if (index >= 0) modalStack.splice(index, 1);
    overlay.classList.remove("is-open");
    dialog.classList.remove("is-open");
    overlay.classList.add("is-closing");
    dialog.classList.add("is-closing");
    window.setTimeout(() => overlay.remove(), prefersReducedMotion() ? 0 : MODAL_CLOSE_MS);
  };

  closeButton.addEventListener("click", close);
  overlay.addEventListener("mousedown", (event) => {
    if (event.target === overlay) close();
  });

  modalStack.push(close);
  document.body.append(overlay);
  requestAnimationFrame(() => {
    overlay.classList.add("is-open");
    dialog.classList.add("is-open");
  });
  closeButton.focus();
  return { body, close };
}
