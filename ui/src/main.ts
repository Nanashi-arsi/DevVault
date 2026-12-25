import "@fontsource-variable/inter";
import "@fontsource/jetbrains-mono/400.css";
import "./styles.css";

import { openCardDetail } from "./card-detail";
import { el } from "./dom";
import { applyMotion } from "./motion";
import { getSecurityStatus, getSettings } from "./api";
import { mountHome } from "./home";
import { mountLockView } from "./lock-view";
import { isLang, onLangChange, setLang, t, translateDocument } from "./i18n";
import { mountKindSection } from "./kind-section";
import { mountGlobalSearch } from "./search";
import { mountSettingsView } from "./settings-view";
import { mountTagsView } from "./tags-view";
import type { AnyCard } from "./types";

const view = document.getElementById("view");
if (!view) {
  throw new Error("Missing #view container");
}
const content: HTMLElement = view;

const navItems = document.querySelectorAll<HTMLAnchorElement>(".nav-item");
const searchInput = document.getElementById("global-search") as HTMLInputElement | null;
const searchPanel = document.getElementById("search-results");

type Mount = (root: HTMLElement) => void;

const MOUNTS: Record<string, Mount> = {
  home: (root) => mountHome(root, navigate),
  code: (root) => mountKindSection(root, "code"),
  commands: (root) => mountKindSection(root, "command"),
  errors: (root) => mountKindSection(root, "error"),
  docs: (root) => mountKindSection(root, "doc"),
  checklists: (root) => mountKindSection(root, "checklist"),
  tags: mountTagsView,
  settings: mountSettingsView,
};

let currentView = "home";

function showEmptyState(): void {
  content.replaceChildren(
    el("div", { className: "empty-state" }, [
      el("h1", { text: t("brand.name") }),
      el("p", { className: "muted", text: t("empty.tagline") }),
    ]),
  );
}

function navigate(name: string): void {
  currentView = name;
  navItems.forEach((item) => item.classList.toggle("active", item.dataset.view === name));
  const mount = MOUNTS[name];
  if (mount) {
    mount(content);
  } else {
    showEmptyState();
  }
  playPageEnter();
}

/** Fades the content area in on navigation. The class is removed on the next frame so the transition runs. */
function playPageEnter(): void {
  content.classList.add("is-entering");
  void content.offsetWidth;
  requestAnimationFrame(() => content.classList.remove("is-entering"));
}

function openCard(card: AnyCard): void {
  openCardDetail(card, () => navigate(currentView));
}

const search =
  searchInput && searchPanel ? mountGlobalSearch(searchInput, searchPanel, openCard) : null;

document.addEventListener("keydown", (event) => {
  if (!(event.ctrlKey || event.metaKey)) return;
  const key = event.key.toLowerCase();
  if (key === "k" && search) {
    event.preventDefault();
    search.focus();
  } else if (key === "n" && !document.querySelector(".modal-overlay")) {
    const button = content.querySelector<HTMLButtonElement>('[data-action="new-card"]');
    if (button) {
      event.preventDefault();
      button.click();
    }
  }
});

navItems.forEach((item) => {
  item.addEventListener("click", (event) => {
    event.preventDefault();
    navigate(item.dataset.view ?? "home");
  });
});

let locked = false;

function showLock(): void {
  locked = true;
  if (searchInput) searchInput.disabled = true;
  mountLockView(content, () => {
    locked = false;
    if (searchInput) searchInput.disabled = false;
    navigate("home");
  });
}

async function start(): Promise<void> {
  try {
    const settings = await getSettings();
    setLang(isLang(settings.language) ? settings.language : "en");
    applyMotion(settings.reduceMotion);
  } catch {
    setLang("en");
    applyMotion(null);
  }
  translateDocument();
  const security = await getSecurityStatus().catch(() => null);
  if (security?.encrypted && !security.unlocked) {
    showLock();
  } else {
    navigate("home");
  }
  onLangChange(() => (locked ? showLock() : navigate(currentView)));
}

void start();
