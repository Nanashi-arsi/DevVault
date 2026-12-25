import { updateCard } from "./api";
import { button, codeBlock, el, field, labelBlock } from "./dom";
import { t } from "./i18n";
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
  get label(): string {
    return t("kind.code.one");
  },
  get plural(): string {
    return t("kind.code.many");
  },
  view: "code",
  summary: (card) => firstLine(card.code),
  badge: (card) => card.language || "plaintext",
  fields: (existing) => {
    const language = selectOf(LANGUAGES, existing?.language || "plaintext");
    const code = areaOf(existing?.code ?? "", 12, t("term.code"), true);
    return {
      nodes: [field(t("term.language"), language), field(t("term.code"), code)],
      read: () => ({ language: language.value, code: code.value }),
    };
  },
  details: () => [],
  actions: (card) => [button(t("action.showCode"), "btn primary", () => showCode(card))],
};

const commandConfig: KindConfig<"command"> = {
  kind: "command",
  get label(): string {
    return t("kind.command.one");
  },
  get plural(): string {
    return t("kind.command.many");
  },
  view: "commands",
  summary: (card) => firstLine(card.command),
  badge: (card) => card.shell || null,
  fields: (existing) => {
    const command = inputOf(existing?.command ?? "", t("hint.commandExample"), "text", true);
    const shell = selectOf(SHELLS, existing?.shell || "bash");
    return {
      nodes: [field(t("term.command"), command), field(t("term.shell"), shell)],
      read: () => ({ command: command.value, shell: shell.value }),
    };
  },
  details: (card) => [labelBlock(t("term.command"), codeBlock(card.command))],
  actions: () => [],
};

const errorConfig: KindConfig<"error"> = {
  kind: "error",
  get label(): string {
    return t("kind.error.one");
  },
  get plural(): string {
    return t("kind.error.many");
  },
  view: "errors",
  summary: (card) => firstLine(card.error_text),
  badge: () => null,
  fields: (existing) => {
    const errorText = areaOf(existing?.error_text ?? "", 4, t("hint.errorMessage"), true);
    const solution = areaOf(existing?.solution ?? "", 6, t("hint.fix"));
    return {
      nodes: [field(t("term.error"), errorText), field(t("term.solution"), solution)],
      read: () => ({ error_text: errorText.value, solution: solution.value }),
    };
  },
  details: (card) => [
    labelBlock(t("term.error"), codeBlock(card.error_text)),
    labelBlock(t("term.solution"), el("p", { className: "detail-text", text: card.solution || t("detail.noSolution") })),
  ],
  actions: () => [],
};

const docConfig: KindConfig<"doc"> = {
  kind: "doc",
  get label(): string {
    return t("kind.doc.one");
  },
  get plural(): string {
    return t("kind.doc.many");
  },
  view: "docs",
  summary: (card) => card.url,
  badge: (card) => hostOf(card.url),
  fields: (existing) => {
    const url = inputOf(existing?.url ?? "", "https://", "url", true);
    const notes = areaOf(existing?.notes ?? "", 6, t("term.notes"));
    return {
      nodes: [field(t("term.url"), url), field(t("term.notes"), notes)],
      read: () => ({ url: url.value.trim(), notes: notes.value }),
    };
  },
  details: (card) => [
    labelBlock(t("term.url"), codeBlock(card.url)),
    labelBlock(t("term.notes"), el("p", { className: "detail-text", text: card.notes || t("detail.noNotes") })),
  ],
  actions: () => [],
};

const checklistConfig: KindConfig<"checklist"> = {
  kind: "checklist",
  get label(): string {
    return t("kind.checklist.one");
  },
  get plural(): string {
    return t("kind.checklist.many");
  },
  view: "checklists",
  summary: (card) => t("checklist.progress", { done: card.items.filter((item) => item.done).length, total: card.items.length }),
  badge: () => null,
  fields: (existing) => {
    const previous = existing?.items ?? [];
    const items = areaOf(previous.map((item) => item.text).join("\n"), 8, t("hint.itemsPerLine"));
    return {
      nodes: [field(t("term.items"), items)],
      read: () => ({ items: itemsFrom(items.value, previous) }),
    };
  },
  details: (card, ctx) => {
    // Ticking an item saves immediately. The closure tracks the latest saved state.
    let current = card;
    const list = el("ul", { className: "checklist" });
    const render = (): void => {
      if (current.items.length === 0) {
        list.replaceChildren(el("li", { className: "muted", text: t("detail.noItems") }));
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
    return [labelBlock(t("term.items"), list)];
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
