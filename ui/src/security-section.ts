import { enableEncryption } from "./api";
import { button, el } from "./dom";
import { t } from "./i18n";
import type { SecurityStatus } from "./types";

const MIN_PASSPHRASE_LENGTH = 8;

/**
 * Settings block for database encryption. Encryption is off by default. Enabling it requires a
 * backup acknowledgement and a repeated passphrase. The passphrase is never stored.
 */
export function securitySection(
  status: SecurityStatus,
  exportBackup: () => Promise<void>,
  onDone: () => void,
): HTMLElement {
  const children: HTMLElement[] = [el("h2", { text: t("security.title") })];

  if (!status.sqlcipherAvailable) {
    children.push(el("p", { className: "muted", text: t("security.unavailable") }));
  } else if (status.encrypted) {
    children.push(
      el("p", { text: t("security.enabled") }),
      el("p", { className: "muted", text: t("security.passphraseNote") }),
    );
  } else {
    const errorLine = el("p", { className: "form-error" });
    const first = el("input", { attrs: { type: "password", autocomplete: "new-password", placeholder: t("security.passphrase") } });
    const second = el("input", { attrs: { type: "password", autocomplete: "new-password", placeholder: t("security.confirm") } });
    const ack = el("input", { className: "t-toggle", attrs: { type: "checkbox", id: "encrypt-ack" } });
    const submit = button(t("security.encrypt"), "btn primary", async () => {
      errorLine.textContent = "";
      if (first.value.length < MIN_PASSPHRASE_LENGTH) {
        errorLine.textContent = t("security.tooShort");
        return;
      }
      if (first.value !== second.value) {
        errorLine.textContent = t("security.mismatch");
        return;
      }
      submit.disabled = true;
      try {
        await enableEncryption(first.value);
        onDone();
      } catch (err) {
        errorLine.textContent = String(err);
        submit.disabled = !ack.checked;
      }
    });
    submit.disabled = true;
    ack.addEventListener("change", () => {
      submit.disabled = !ack.checked;
    });

    children.push(
      el("p", { className: "settings-warning", text: t("security.warning") }),
      el("div", { className: "settings-actions" }, [button(t("security.exportFirst"), "btn", () => void exportBackup())]),
      el("label", { className: "check-row" }, [ack, el("span", { text: t("security.ack") })]),
      el("div", { className: "lock-form" }, [first, second, submit]),
      errorLine,
    );
  }

  return el("section", { className: "settings-section" }, children);
}
