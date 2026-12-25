import "@fontsource-variable/inter";
import "@fontsource/jetbrains-mono/400.css";
import "./styles.css";

import { el } from "./dom";
import { mountHome } from "./home";
import { mountKindSection } from "./kind-section";
import { mountSettingsView } from "./settings-view";
import { mountTagsView } from "./tags-view";

const view = document.getElementById("view");
if (!view) {
  throw new Error("Missing #view container");
}
const content: HTMLElement = view;

const navItems = document.querySelectorAll<HTMLAnchorElement>(".nav-item");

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

function showEmptyState(): void {
  content.replaceChildren(
    el("div", { className: "empty-state" }, [
      el("h1", { text: "Dev Vault" }),
      el("p", { className: "muted", text: "Your offline developer second brain." }),
    ]),
  );
}

function navigate(name: string): void {
  navItems.forEach((item) => item.classList.toggle("active", item.dataset.view === name));
  const mount = MOUNTS[name];
  if (mount) {
    mount(content);
  } else {
    showEmptyState();
  }
}

navItems.forEach((item) => {
  item.addEventListener("click", (event) => {
    event.preventDefault();
    navigate(item.dataset.view ?? "home");
  });
});

navigate("home");
