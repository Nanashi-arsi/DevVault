import { createCard, updateCard } from "./api";
import { el, field, openModal } from "./dom";
import { t } from "./i18n";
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
  const modal = openModal(existing ? t("form.editTitle", { kind: config.label.toLowerCase() }) : t("form.newTitle", { kind: config.label.toLowerCase() }), { wide: true });

  const title = el("input", { attrs: { type: "text", maxlength: "200", placeholder: t("term.title") } });
  title.value = existing?.title ?? "";

  const description = el("textarea", { attrs: { rows: "2", placeholder: t("hint.shortDescription") } });
  description.value = existing?.description ?? "";

  const specific = config.fields(existing);

  const tags = el("input", { attrs: { type: "text", placeholder: "rust, async, sql" } });
  tags.value = existing?.tags.join(", ") ?? "";

  const errorLine = el("p", { className: "form-error" });
  const cancel = el("button", { className: "btn ghost", text: t("action.cancel"), attrs: { type: "button" } });
  const save = el("button", { className: "btn primary", text: t("action.save"), attrs: { type: "button" } });

  cancel.addEventListener("click", () => modal.close());
  save.addEventListener("click", async () => {
    const name = title.value.trim();
    if (name === "") {
      errorLine.textContent = t("form.titleRequired");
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

  modal.body.addEventListener("keydown", (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      save.click();
    }
  });

  modal.body.append(
    el("div", { className: "form" }, [
      field(t("term.title"), title),
      field(t("term.description"), description),
      ...specific.nodes,
      field(t("hint.tagsLabel"), tags),
      errorLine,
      el("div", { className: "actions" }, [cancel, save]),
    ]),
  );
  title.focus();
}
