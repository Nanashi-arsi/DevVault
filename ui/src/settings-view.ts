import { open, save } from "@tauri-apps/plugin-dialog";

import * as api from "./api";
import { button, el } from "./dom";
import type { ImportReport, Settings } from "./types";

const DEFAULT_INBOX_LABEL = "Default folder inside the app data directory";

/** Settings: data export and import, and the inbox folder. */
export function mountSettingsView(root: HTMLElement): void {
  const status = el("p", { className: "muted settings-status", attrs: { role: "status" } });
  const report = el("div", { className: "settings-report" });
  const inboxPath = el("p", { className: "settings-path" });
  const autoScan = el("input", { attrs: { type: "checkbox", id: "inbox-auto-scan" } });
  const actions = el("div", { className: "settings-actions" });

  function setStatus(text: string): void {
    status.textContent = text;
  }

  function showReport(label: string, result: ImportReport): void {
    const summary = `${label}: ${result.imported} imported, ${result.updated} updated, ${result.skipped} skipped, ${result.failed.length} failed.`;
    setStatus(summary);
    report.replaceChildren(
      ...result.failed.map((message) => el("div", { className: "settings-failure", text: message })),
    );
  }

  async function run(task: () => Promise<void>): Promise<void> {
    try {
      await task();
    } catch (err) {
      setStatus(`Something went wrong: ${String(err)}`);
    }
  }

  function pickOne(result: string | string[] | null): string | null {
    return typeof result === "string" ? result : null;
  }

  function renderInbox(settings: Settings): void {
    inboxPath.textContent = settings.inboxPath ?? DEFAULT_INBOX_LABEL;
    autoScan.checked = settings.inboxAutoScan;
  }

  const exportJson = button("Export JSON", "btn", () =>
    run(async () => {
      const path = await save({
        defaultPath: "dev-vault-backup.json",
        filters: [{ name: "JSON", extensions: ["json"] }],
      });
      if (!path) return;
      await api.exportJson(path);
      setStatus("Backup saved.");
    }),
  );

  const exportMarkdown = button("Export Markdown", "btn", () =>
    run(async () => {
      const dir = pickOne(await open({ directory: true, multiple: false, title: "Choose export folder" }));
      if (!dir) return;
      const count = await api.exportMarkdown(dir);
      setStatus(`Exported ${count} Markdown files.`);
    }),
  );

  const importJson = button("Import JSON", "btn", () =>
    run(async () => {
      const path = pickOne(
        await open({ multiple: false, filters: [{ name: "JSON", extensions: ["json"] }] }),
      );
      if (!path) return;
      showReport("Import JSON", await api.importJson(path));
    }),
  );

  const importFolder = button("Import folder", "btn", () =>
    run(async () => {
      const dir = pickOne(await open({ directory: true, multiple: false, title: "Choose folder to import" }));
      if (!dir) return;
      showReport("Import folder", await api.importFolder(dir));
    }),
  );

  const chooseInbox = button("Choose inbox folder", "btn", () =>
    run(async () => {
      const dir = pickOne(await open({ directory: true, multiple: false, title: "Choose inbox folder" }));
      if (!dir) return;
      renderInbox(await api.setInboxPath(dir));
      setStatus("Inbox folder updated.");
    }),
  );

  const resetInbox = button("Use default inbox", "btn ghost", () =>
    run(async () => {
      renderInbox(await api.setInboxPath(null));
      setStatus("Inbox folder reset to the default.");
    }),
  );

  const scanInbox = button("Scan inbox", "btn primary", () =>
    run(async () => {
      showReport("Scan inbox", await api.scanInbox());
    }),
  );

  autoScan.addEventListener("change", () =>
    run(async () => {
      renderInbox(await api.setInboxAutoScan(autoScan.checked));
      setStatus(autoScan.checked ? "Inbox will be scanned at startup." : "Startup scan is off.");
    }),
  );

  actions.append(exportJson, exportMarkdown, importJson, importFolder);

  root.replaceChildren(
    el("div", { className: "section-header" }, [el("h1", { text: "Settings" })]),
    el("section", { className: "settings-section" }, [
      el("h2", { text: "Data" }),
      el("p", {
        className: "muted",
        text: "Back up every card to JSON, or export and import Markdown files. Imports never remove existing cards.",
      }),
      actions,
    ]),
    el("section", { className: "settings-section" }, [
      el("h2", { text: "Inbox" }),
      el("p", {
        className: "muted",
        text: "Drop .md or .json files into the inbox folder, then scan. Files with content already in the vault are skipped.",
      }),
      inboxPath,
      el("div", { className: "settings-actions" }, [chooseInbox, resetInbox, scanInbox]),
      el("label", { className: "check-row" }, [autoScan, el("span", { text: "Scan the inbox at startup" })]),
    ]),
    status,
    report,
  );

  run(async () => renderInbox(await api.getSettings()));
}
