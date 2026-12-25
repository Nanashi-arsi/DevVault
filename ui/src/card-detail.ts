import { deleteCard } from "./api";
import { openCardForm } from "./card-form";
import { button, chipList, el, openModal } from "./dom";
import { formatDate } from "./format";
import { configFor } from "./kinds";
import type { AnyCard } from "./types";

/** Opens the detail modal for any card. `onChanged` runs after an edit, a delete, or a checklist change. */
export function openCardDetail(card: AnyCard, onChanged: () => void): void {
  const config = configFor(card.kind);
  const modal = openModal(card.title);

  const badgeText = config.badge(card);
  const meta = el("div", { className: "meta" }, [
    badgeText ? el("span", { className: "badge", text: badgeText }) : null,
    el("span", { className: "muted", text: `Updated ${formatDate(card.updated_at)}` }),
  ]);
  const description = el("p", {
    className: "detail-description",
    text: card.description || "No description.",
  });
  const errorLine = el("p", { className: "form-error" });

  const deleteButton = button("Delete", "btn danger", () => {
    // Two-step confirmation without a native dialog.
    if (deleteButton.dataset.armed !== "true") {
      deleteButton.dataset.armed = "true";
      deleteButton.textContent = "Confirm delete";
      return;
    }
    deleteButton.disabled = true;
    deleteCard(card.kind, card.id)
      .then(() => {
        modal.close();
        onChanged();
      })
      .catch((error: unknown) => {
        errorLine.textContent = String(error);
        deleteButton.disabled = false;
        deleteButton.dataset.armed = "";
        deleteButton.textContent = "Delete";
      });
  });
  const editButton = button("Edit", "btn ghost", () => {
    modal.close();
    openCardForm(card.kind, card, onChanged);
  });

  modal.body.append(
    meta,
    description,
    ...config.details(card, { refresh: onChanged }),
    chipList(card.tags),
    errorLine,
    el("div", { className: "actions" }, [deleteButton, editButton, ...config.actions(card)]),
  );
}
