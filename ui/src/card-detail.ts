import { deleteCard } from "./api";
import { showCardForm } from "./card-form";
import { chipList, el, languageBadge, openModal } from "./dom";
import { formatDate } from "./format";
import { showCode } from "./show-code";
import type { CodeCard } from "./types";

/** Opens the detail modal for a card. `onChanged` runs after an edit or delete. */
export function showCardDetail(card: CodeCard, onChanged: () => void): void {
  const modal = openModal(card.title);

  const meta = el("div", { className: "meta" }, [
    languageBadge(card.language),
    el("span", { className: "muted", text: `Updated ${formatDate(card.updated_at)}` }),
  ]);
  const description = el("p", {
    className: "detail-description",
    text: card.description || "No description.",
  });
  const errorLine = el("p", { className: "form-error" });

  const deleteButton = el("button", { className: "btn danger", text: "Delete", attrs: { type: "button" } });
  const editButton = el("button", { className: "btn ghost", text: "Edit", attrs: { type: "button" } });
  const showButton = el("button", { className: "btn primary", text: "Show code", attrs: { type: "button" } });

  let armed = false;
  deleteButton.addEventListener("click", async () => {
    // Two-step confirmation without a native dialog.
    if (!armed) {
      armed = true;
      deleteButton.textContent = "Confirm delete";
      return;
    }
    deleteButton.disabled = true;
    try {
      await deleteCard("code", card.id);
      modal.close();
      onChanged();
    } catch (error) {
      errorLine.textContent = String(error);
      deleteButton.disabled = false;
      deleteButton.textContent = "Delete";
      armed = false;
    }
  });
  editButton.addEventListener("click", () => {
    modal.close();
    showCardForm(card, onChanged);
  });
  showButton.addEventListener("click", () => showCode(card));

  modal.body.append(
    meta,
    description,
    chipList(card.tags),
    errorLine,
    el("div", { className: "actions" }, [deleteButton, editButton, showButton]),
  );
}
