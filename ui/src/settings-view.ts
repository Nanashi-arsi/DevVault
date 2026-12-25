import { open, save } from "@tauri-apps/plugin-dialog";

import * as api from "./api";
import { button, el } from "./dom";
import { getLang, type Lang, setLang, t } from "./i18n";
import { applyMotion, systemPrefersReduce } from "./motion";
import { securitySection } from "./security-section";
import type { AppInfo, ImportReport, SecurityStatus, Settings } from "./types";

const LANGUAGE_NAMES: Array<{ lang: Lang; name: string }> = [
  { lang: "en", name: "English" },
  { lang: "ru", name: "Русский" },
];

/** Settings: language, data export and import, the inbox folder, theme, and shortcuts. */
export function mountSettingsView(root: HTMLElement): void {
  const status = el("p", { className: "muted settings-status t-toast", attrs: { role: "status" } });
  const report = el("div", { className: "settings-report" });
  const inboxPath = el("p", { className: "settings-path" });
  const autoScan = el("input", { className: "t-toggle", attrs: { type: "checkbox", id: "inbox-auto-scan" } });
  const languageButtons = new Map<Lang, HTMLButtonElement>();

  const reduceMotion = el("input", { className: "t-toggle", attrs: { type: "checkbox", id: "reduce-motion" } });

  function renderMotion(settings: Settings): void {
    reduceMotion.checked = settings.reduceMotion ?? systemPrefersReduce();
  }

  function setStatus(text: string): void {
    status.classList.remove("is-open");
    void status.offsetWidth;
    status.textContent = text;
    status.classList.add("is-open");
  }

  function showReport(labelKey: "report.importJson" | "report.importFolder" | "report.scanInbox", result: ImportReport): void {
    setStatus(
      t("report.line", {
        label: t(labelKey),
        imported: result.imported,
        updated: result.updated,
        skipped: result.skipped,
        failed: result.failed.length,
      }),
    );
    report.replaceChildren(
      ...result.failed.map((message) => el("div", { className: "settings-failure", text: message })),
    );
  }

  async function run(task: () => Promise<void>): Promise<void> {
    try {
      await task();
    } catch (err) {
      setStatus(t("settings.error", { error: String(err) }));
    }
  }

  function pickOne(result: string | string[] | null): string | null {
    return typeof result === "string" ? result : null;
  }

  function renderLanguage(): void {
    const current = getLang();
    languageButtons.forEach((node, lang) => {
      node.classList.toggle("active", lang === current);
      node.setAttribute("aria-pressed", String(lang === current));
    });
  }

  function renderInbox(settings: Settings): void {
    inboxPath.textContent = settings.inboxPath ?? t("settings.inboxDefault");
    autoScan.checked = settings.inboxAutoScan;
  }

  const languageGroup = el("div", { className: "segmented", attrs: { role: "group" } });
  for (const { lang, name } of LANGUAGE_NAMES) {
    const node = button(name, "btn segment", () =>
      run(async () => {
        await api.setLanguage(lang);
        setLang(lang);
      }),
    );
    languageButtons.set(lang, node);
    languageGroup.append(node);
  }

  const exportBackup = async (): Promise<void> => {
    const path = await save({
      defaultPath: "dev-vault-backup.json",
      filters: [{ name: "JSON", extensions: ["json"] }],
    });
    if (!path) return;
    await api.exportJson(path);
    setStatus(t("settings.backupSaved"));
  };
  const exportJson = button(t("settings.exportJson"), "btn", () => run(exportBackup));

  const exportMarkdown = button(t("settings.exportMarkdown"), "btn", () =>
    run(async () => {
      const dir = pickOne(await open({ directory: true, multiple: false, title: t("dialog.exportFolder") }));
      if (!dir) return;
      const count = await api.exportMarkdown(dir);
      setStatus(t("settings.exported", { count }));
    }),
  );

  const importJson = button(t("settings.importJson"), "btn", () =>
    run(async () => {
      const path = pickOne(
        await open({ multiple: false, filters: [{ name: "JSON", extensions: ["json"] }] }),
      );
      if (!path) return;
      showReport("report.importJson", await api.importJson(path));
    }),
  );

  const importFolder = button(t("settings.importFolder"), "btn", () =>
    run(async () => {
      const dir = pickOne(await open({ directory: true, multiple: false, title: t("dialog.importFolder") }));
      if (!dir) return;
      showReport("report.importFolder", await api.importFolder(dir));
    }),
  );

  const chooseInbox = button(t("settings.chooseInbox"), "btn", () =>
    run(async () => {
      const dir = pickOne(await open({ directory: true, multiple: false, title: t("dialog.inboxFolder") }));
      if (!dir) return;
      renderInbox(await api.setInboxPath(dir));
      setStatus(t("settings.inboxUpdated"));
    }),
  );

  const resetInbox = button(t("settings.useDefaultInbox"), "btn ghost", () =>
    run(async () => {
      renderInbox(await api.setInboxPath(null));
      setStatus(t("settings.inboxReset"));
    }),
  );

  const scanInbox = button(t("settings.scanInbox"), "btn primary", () =>
    run(async () => {
      showReport("report.scanInbox", await api.scanInbox());
    }),
  );

  autoScan.addEventListener("change", () =>
    run(async () => {
      renderInbox(await api.setInboxAutoScan(autoScan.checked));
      setStatus(autoScan.checked ? t("settings.autoScanOn") : t("settings.autoScanOff"));
    }),
  );

  const shortcuts = ["settings.shortcutSearch", "settings.shortcutNew", "settings.shortcutSave", "settings.shortcutClose"] as const;

  root.replaceChildren(
    el("div", { className: "section-header" }, [el("h1", { text: t("settings.title") })]),
    el("section", { className: "settings-section" }, [
      el("h2", { text: t("settings.language") }),
      el("p", { className: "muted", text: t("settings.languageHint") }),
      languageGroup,
    ]),
    el("section", { className: "settings-section" }, [
      el("h2", { text: t("settings.data") }),
      el("p", { className: "muted", text: t("settings.dataHint") }),
      el("div", { className: "settings-actions" }, [exportJson, exportMarkdown, importJson, importFolder]),
    ]),
    el("section", { className: "settings-section" }, [
      el("h2", { text: t("settings.inbox") }),
      el("p", { className: "muted", text: t("settings.inboxHint") }),
      inboxPath,
      el("div", { className: "settings-actions" }, [chooseInbox, resetInbox, scanInbox]),
      el("label", { className: "check-row" }, [autoScan, el("span", { text: t("settings.autoScan") })]),
    ]),
    el("section", { className: "settings-section" }, [
      el("h2", { text: t("settings.theme") }),
      el("p", { className: "muted", text: t("settings.themeDark") }),
      el("label", { className: "check-row" }, [reduceMotion, el("span", { text: t("settings.reduceMotion") })]),
      el("p", { className: "muted", text: t("settings.reduceMotionHint") }),
    ]),
    el("section", { className: "settings-section" }, [
      el("h2", { text: t("settings.shortcuts") }),
      el(
        "ul",
        { className: "shortcut-list" },
        shortcuts.map((key) => el("li", { text: t(key) })),
      ),
    ]),
    status,
    report,
  );

  const aboutText = el("p", { className: "muted" });
  root.append(
    el("section", { className: "settings-section" }, [
      el("h2", { text: t("about.title") }),
      el("p", { text: t("brand.name") }),
      aboutText,
      el("p", { className: "muted", text: t("about.description") }),
      el("p", { className: "muted about-byline", text: t("about.byline") }),
    ]),
  );

  renderLanguage();
  run(async () => {
    const settings = await api.getSettings();
    renderInbox(settings);
    renderMotion(settings);
  });
  reduceMotion.addEventListener("change", () =>
    run(async () => {
      const settings = await api.setReduceMotion(reduceMotion.checked);
      applyMotion(settings.reduceMotion);
      renderMotion(settings);
    }),
  );
  run(async () => {
    const info: AppInfo = await api.appInfo();
    aboutText.textContent = t("about.version", { version: info.version });
  });
  run(async () => {
    const security: SecurityStatus = await api.getSecurityStatus();
    root.insertBefore(
      securitySection(security, exportBackup, () => mountSettingsView(root)),
      status,
    );
  });
}
