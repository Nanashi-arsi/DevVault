import { updateCard } from "./api";
import { button, codeBlock, el, field, labelBlock } from "./dom";
import { showCode } from "./show-code";
import type { CardKind, CardOf, ChecklistItem } from "./types";

/** Kind-specific form controls. `read` returns the fields that the form merges into the card. */
export interface FieldSet {
  nodes: HTMLElement[];
  read(): Record<string, unknown>;
}

export interface DetailContext {
  refresh: () => void;
}

/** Per-kind presentation and form behaviour. Shared fields (title, description, tags) live in the form. */
export interface KindConfig<K extends CardKind> {
  kind: K;
  label: string;
  plural: string;
  view: string;
  summary(card: CardOf<K>): string;
  badge(card: CardOf<K>): string | null;
  fields(existing: CardOf<K> | null): FieldSet;
  details(card: CardOf<K>, ctx: DetailContext): HTMLElement[];
  actions(card: CardOf<K>): HTMLElement[];
}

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

const SHELLS = ["bash", "zsh", "fish", "sh", "powershell", "cmd"];

function firstLine(text: string): string {
  return text
    .split("\n")
    .map((line) => line.trim())
    .find((line) => line !== "") ?? "";
}

function hostOf(url: string): string | null {
  try {
    return new URL(url).host || null;
  } catch {
    return null;
  }
}

function selectOf(options: string[], value: string): HTMLSelectElement {
  const select = el("select");
  const all = value === "" || options.includes(value) ? options : [...options, value];
  for (const name of all) {
    select.append(el("option", { text: name, attrs: { value: name } }));
  }
  select.value = value || options[0];
  return select;
}

function inputOf(value: string, placeholder: string, type = "text", mono = false): HTMLInputElement {
  const input = el("input", {
    className: mono ? "mono" : undefined,
    attrs: { type, placeholder, spellcheck: "false" },
  });
  input.value = value;
  return input;
}

function areaOf(value: string, rows: number, placeholder: string, mono = false): HTMLTextAreaElement {
  const area = el("textarea", {
    className: mono ? "mono" : undefined,
    attrs: { rows: String(rows), placeholder, spellcheck: "false" },
  });
  area.value = value;
  return area;
}

function itemsFrom(text: string, previous: ChecklistItem[]): ChecklistItem[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "")
    .map((line, position) => {
      const prior = previous.find((item) => item.text === line);
      return { id: prior?.id ?? "", position, text: line, done: prior?.done ?? false };
    });
}

const codeConfig: KindConfig<"code"> = {
  kind: "code",
  label: "Code",
  plural: "Code",
  view: "code",
  summary: (card) => firstLine(card.code),
  badge: (card) => card.language || "plaintext",
  fields: (existing) => {
    const language = selectOf(LANGUAGES, existing?.language || "plaintext");
    const code = areaOf(existing?.code ?? "", 12, "Code", true);
    return {
      nodes: [field("Language", language), field("Code", code)],
      read: () => ({ language: language.value, code: code.value }),
    };
  },
  details: () => [],
  actions: (card) => [button("Show code", "btn primary", () => showCode(card))],
};

const commandConfig: KindConfig<"command"> = {
  kind: "command",
  label: "Command",
  plural: "Commands",
  view: "commands",
  summary: (card) => firstLine(card.command),
  badge: (card) => card.shell || null,
  fields: (existing) => {
    const command = inputOf(existing?.command ?? "", "For example: git status", "text", true);
    const shell = selectOf(SHELLS, existing?.shell || "bash");
    return {
      nodes: [field("Command", command), field("Shell", shell)],
      read: () => ({ command: command.value, shell: shell.value }),
    };
  },
  details: (card) => [labelBlock("Command", codeBlock(card.command))],
  actions: () => [],
};

const errorConfig: KindConfig<"error"> = {
  kind: "error",
  label: "Error",
  plural: "Errors",
  view: "errors",
  summary: (card) => firstLine(card.error_text),
  badge: () => null,
  fields: (existing) => {
    const errorText = areaOf(existing?.error_text ?? "", 4, "Error message", true);
    const solution = areaOf(existing?.solution ?? "", 6, "What fixed it");
    return {
      nodes: [field("Error", errorText), field("Solution", solution)],
      read: () => ({ error_text: errorText.value, solution: solution.value }),
    };
  },
  details: (card) => [
    labelBlock("Error", codeBlock(card.error_text)),
    labelBlock("Solution", el("p", { className: "detail-text", text: card.solution || "No solution recorded." })),
  ],
  actions: () => [],
};

const docConfig: KindConfig<"doc"> = {
  kind: "doc",
  label: "Doc",
  plural: "Docs",
  view: "docs",
  summary: (card) => card.url,
  badge: (card) => hostOf(card.url),
  fields: (existing) => {
    const url = inputOf(existing?.url ?? "", "https://", "url", true);
    const notes = areaOf(existing?.notes ?? "", 6, "Notes");
    return {
      nodes: [field("URL", url), field("Notes", notes)],
      read: () => ({ url: url.value.trim(), notes: notes.value }),
    };
  },
  details: (card) => [
    labelBlock("URL", codeBlock(card.url)),
    labelBlock("Notes", el("p", { className: "detail-text", text: card.notes || "No notes." })),
  ],
  actions: () => [],
};

const checklistConfig: KindConfig<"checklist"> = {
  kind: "checklist",
  label: "Checklist",
  plural: "Checklists",
  view: "checklists",
  summary: (card) => `${card.items.filter((item) => item.done).length}/${card.items.length} done`,
  badge: () => null,
  fields: (existing) => {
    const previous = existing?.items ?? [];
    const items = areaOf(previous.map((item) => item.text).join("\n"), 8, "One item per line");
    return {
      nodes: [field("Items", items)],
      read: () => ({ items: itemsFrom(items.value, previous) }),
    };
  },
  details: (card, ctx) => {
    // Ticking an item saves immediately. The closure tracks the latest saved state.
    let current = card;
    const list = el("ul", { className: "checklist" });
    const render = (): void => {
      if (current.items.length === 0) {
        list.replaceChildren(el("li", { className: "muted", text: "No items." }));
        return;
      }
      list.replaceChildren(
        ...current.items.map((item) => {
          const box = el("input", { attrs: { type: "checkbox" } });
          box.checked = item.done;
          box.addEventListener("change", async () => {
            const next = {
              ...current,
              items: current.items.map((other) =>
                other.id === item.id ? { ...other, done: box.checked } : other,
              ),
            };
            try {
              current = (await updateCard(next)) as CardOf<"checklist">;
              ctx.refresh();
            } catch {
              box.checked = !box.checked;
            }
          });
          return el("li", {}, [el("label", { className: "check-row" }, [box, el("span", { text: item.text })])]);
        }),
      );
    };
    render();
    return [labelBlock("Items", list)];
  },
  actions: () => [],
};

const KIND_CONFIGS = {
  code: codeConfig,
  command: commandConfig,
  error: errorConfig,
  doc: docConfig,
  checklist: checklistConfig,
} as const;

export const KIND_ORDER: CardKind[] = ["code", "command", "error", "doc", "checklist"];

/** Returns the config for any kind. The per-kind types are erased here at the registry boundary. */
export function configFor(kind: CardKind): KindConfig<CardKind> {
  return KIND_CONFIGS[kind] as unknown as KindConfig<CardKind>;
}
