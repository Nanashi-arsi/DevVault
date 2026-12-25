import { createCard, updateCard } from "./api";
import { el, field, openModal } from "./dom";
import { configFor } from "./kinds";
import type { AnyCard, CardKind } from "./types";

export function parseTags(raw: string): string[] {
  return raw
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => tag.length > 0);
}

/** Opens the create (`existing` is null) or edit form for a card of `kind`. */
export function openCardForm(kind: CardKind, existing: AnyCard | null, onSaved: (card: AnyCard) => void): void {
  const config = configFor(kind);
  const modal = openModal(`${existing ? "Edit" : "New"} ${config.label.toLowerCase()}`, { wide: true });

  const title = el("input", { attrs: { type: "text", maxlength: "200", placeholder: "Title" } });
  title.value = existing?.title ?? "";

  const description = el("textarea", { attrs: { rows: "2", placeholder: "Short description" } });
  description.value = existing?.description ?? "";

  const specific = config.fields(existing);

  const tags = el("input", { attrs: { type: "text", placeholder: "rust, async, sql" } });
  tags.value = existing?.tags.join(", ") ?? "";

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
    const payload = {
      ...specific.read(),
      kind,
      id: existing?.id ?? "",
      title: name,
      description: description.value.trim(),
      tags: parseTags(tags.value),
      created_at: existing?.created_at ?? now,
      updated_at: now,
    } as unknown as AnyCard;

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
      ...specific.nodes,
      field("Tags (comma separated)", tags),
      errorLine,
      el("div", { className: "actions" }, [cancel, save]),
    ]),
  );
  title.focus();
}
