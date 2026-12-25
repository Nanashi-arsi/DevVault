import "@fontsource-variable/inter";
import "@fontsource/jetbrains-mono/400.css";
import "./styles.css";

import { mountCodeSection } from "./code-section";
import { el } from "./dom";

const view = document.getElementById("view");
if (!view) {
  throw new Error("Missing #view container");
}
const content: HTMLElement = view;

const navItems = document.querySelectorAll<HTMLAnchorElement>(".nav-item");

function showEmptyState(): void {
  content.replaceChildren(
    el("div", { className: "empty-state" }, [
      el("h1", { text: "Dev Vault" }),
      el("p", { className: "muted", text: "Your offline developer second brain." }),
    ]),
  );
}

function showView(name: string): void {
  if (name === "code") {
    mountCodeSection(content);
  } else {
    showEmptyState();
  }
}

navItems.forEach((item) => {
  item.addEventListener("click", (event) => {
    event.preventDefault();
    navItems.forEach((other) => other.classList.remove("active"));
    item.classList.add("active");
    showView(item.dataset.view ?? "home");
  });
});

const initial = document.querySelector<HTMLAnchorElement>('.nav-item[data-view="code"]');
initial?.classList.add("active");
showView("code");
