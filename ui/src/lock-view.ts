import { unlock } from "./api";
import { button, el } from "./dom";
import { t } from "./i18n";

const INVALID_PASSPHRASE = "INVALID_PASSPHRASE";

/** Shown at startup while the database is encrypted and locked. */
export function mountLockView(root: HTMLElement, onUnlocked: () => void): void {
  const input = el("input", {
    attrs: {
      type: "password",
      autocomplete: "current-password",
      placeholder: t("security.passphrase"),
      "aria-label": t("security.passphrase"),
    },
  });
  const error = el("p", { className: "form-error" });

  async function submit(): Promise<void> {
    error.textContent = "";
    try {
      await unlock(input.value);
      onUnlocked();
    } catch (err) {
      const message = String(err);
      error.textContent = message.includes(INVALID_PASSPHRASE)
        ? t("security.wrongPassphrase")
        : t("error.load", { error: message });
      input.select();
    }
  }

  input.addEventListener("keydown", (event) => {
    if (event.key === "Enter") void submit();
  });

  root.replaceChildren(
    el("section", { className: "lock-view" }, [
      el("h1", { text: t("brand.name") }),
      el("p", { className: "muted", text: t("security.lockedHint") }),
      el("div", { className: "lock-form" }, [input, button(t("security.unlock"), "btn primary", () => void submit())]),
      error,
    ]),
  );
  input.focus();
}
