import { createCard, updateCard } from "./api";
import { el, openModal } from "./dom";
import type { CodeCard } from "./types";

const LANGUAGES = [
  "plaintext",
  "typescript",
  "javascript",
  "rust",
  "python",
  "go",
  "java",
  "csharp",
  "cpp",
  "c",
  "sql",
  "bash",
  "powershell",
  "json",
  "yaml",
  "html",
  "css",
  "markdown",
];

export function parseTags(raw: string): string[] {
  return raw
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => tag.length > 0);
}

function field(label: string, control: HTMLElement): HTMLElement {
  return el("label", { className: "field" }, [el("span", { className: "field-label", text: label }), control]);
}

/** Opens the create (`existing` is null) or edit form. `onSaved` runs after a successful save. */
export function showCardForm(existing: CodeCard | null, onSaved: (card: CodeCard) => void): void {
  const modal = openModal(existing ? "Edit card" : "New card", { wide: true });

  const title = el("input", { attrs: { type: "text", maxlength: "200", placeholder: "Title" } });
  title.value = existing?.title ?? "";

  const description = el("textarea", { attrs: { rows: "2", placeholder: "Short description" } });
  description.value = existing?.description ?? "";

  const language = el("select");
  const languages = existing && !LANGUAGES.includes(existing.language)
    ? [...LANGUAGES, existing.language]
    : LANGUAGES;
  for (const name of languages) {
    language.append(el("option", { text: name, attrs: { value: name } }));
  }
  language.value = existing?.language || "plaintext";

  const tags = el("input", { attrs: { type: "text", placeholder: "rust, async, sql" } });
  tags.value = existing?.tags.join(", ") ?? "";

  const code = el("textarea", {
    className: "mono",
    attrs: { rows: "12", placeholder: "Code", spellcheck: "false" },
  });
  code.value = existing?.code ?? "";

  const errorLine = el("p", { className: "form-error" });
  const cancel = el("button", { className: "btn ghost", text: "Cancel", attrs: { type: "button" } });
  const save = el("button", { className: "btn primary", text: "Save", attrs: { type: "button" } });

  cancel.addEventListener("click", () => modal.close());
  save.addEventListener("click", async () => {
    const name = title.value.trim();
    if (name === "") {
      errorLine.textContent = "Title is required.";
      title.focus();
      return;
    }
    const now = new Date().toISOString();
    const payload: CodeCard = {
      kind: "code",
      id: existing?.id ?? "",
      title: name,
      description: description.value.trim(),
      language: language.value,
      code: code.value,
      tags: parseTags(tags.value),
      created_at: existing?.created_at ?? now,
      updated_at: now,
    };
    save.disabled = true;
    errorLine.textContent = "";
    try {
      const saved = existing ? await updateCard(payload) : await createCard(payload);
      modal.close();
      onSaved(saved);
    } catch (error) {
      errorLine.textContent = String(error);
      save.disabled = false;
    }
  });

  modal.body.append(
    el("div", { className: "form" }, [
      field("Title", title),
      field("Description", description),
      el("div", { className: "form-row" }, [
        field("Language", language),
        field("Tags (comma separated)", tags),
      ]),
      field("Code", code),
      errorLine,
      el("div", { className: "actions" }, [cancel, save]),
    ]),
  );
  title.focus();
}
