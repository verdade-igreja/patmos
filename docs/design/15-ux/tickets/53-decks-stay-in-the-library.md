# 53 A deck must not vanish from the library

Status: built
Priority: P1
Size: L
Blocked by: 04
Design: none needed; words, behaviour or an existing widget

## Problem

Biblioteca ▸ Slides looks like a library, but a deck is stored only as a run-order item (`decks`, `patmos-library/src/lib.rs:1413`). Remove it from the last run order that has it and it is gone from Slides too, without a word: the sermon's order, name and timings must be built again. Editing a deck in one run order also makes a second entry with the same name. From Slides a deck cannot be renamed, edited or deleted: `Intent::Delete` handles only songs and media (`app/library_panel.rs:632`).

## What

- Decks get their own place in the library. A run-order item points to one, as a song's does.
- A migration makes one deck of each distinct entry that Slides lists today. No run order changes.
- An edit in the run order changes the deck everywhere. When another run order uses it, the notice bar says so and offers "Só neste roteiro", which makes a copy.
- Slides gets the "⋯" that the other tabs have: Editar, Renomear, Duplicar, Excluir.
- Removing an image from a deck, and deleting a deck, offer "Desfazer" (ticket 04). Today `remove_deck_image` has no way back.

## Done when

- Tests: remove from the only run order, the deck stays; edit with one and with two users; copy; delete one in use; undo of an image and of a deck.
- The migration is tested on a library with repeated names, changed copies and a deleted image.
- A live deck does not change slide when it is edited.
- `scripts/check.sh` passes.

## Notes from implementation

Decks now live in `decks` and `deck_slides`. A run-order item points at one with `items.deck_id`. Migration 21 runs in one transaction: it creates those tables, makes one deck of each distinct Slides entry (same name and same images), points every deck item at it, and drops `deck_images`. Interval and loop stay on the item, so a run order does not change. A deleted image is already gone from `deck_images` before the fill, and stays gone.

Removing a deck from its last run order leaves it in Slides. An edit in the run order changes that deck everywhere. When another run order uses it, the notice says so and offers "Só neste roteiro", which puts the edit on a copy and gives the other run orders the deck as it was. Slides rows have the same right-click menu as Músicas and Mídia: Editar, Renomear, Duplicar, Excluir. Those tabs have no per-row "⋯"; the menu is the one they already use. Editar opens the deck in the open run order, adding it when it is not there. Excluir removes the deck from the library and from every run order. A deck that is on air asks first, with the same question as removing a live item, and then ends it. "Desfazer" puts the deck back. Removing an image offers "Desfazer", and that offer replaces an older notice unless this save failed. One name or image edit is one undo step.

Undo of a deck skips an image that has been deleted since, and skips a run-order item whose run order is gone. A missing background or template on a restored item becomes none.

Before the first migration that changes an existing library file, Patmos keeps one copy beside it (`patmos.db.before-21`), made with `VACUUM INTO` so it matches the WAL. A new file, an in-memory library, and a file already at this version keep no copy. If the copy cannot be written, the failure is logged and the migration still runs. Only the newest such copy is kept.

The v6 migration test now looks for the `decks` table after a full open, because `deck_images` is dropped by migration 21.

Checked by test: migration on a v20 library with repeated names, a changed copy and a deleted image; a file library keeping `patmos.db.before-21` from before that migration, a new or up-to-date file keeping none, and only the newest copy kept; remove from the only run order, the deck stays; edit with one user and with two; copy; delete one in use and undo; undo of a removed image; a live deck keeps its slide when an earlier image is removed; removing an image offers undo over an older notice; deleting a live deck from Slides asks first and then ends it; restore of a deck after an image and a run order were deleted.

Not checked: a real church library file, a real projector, Windows, Mac, or a volunteer editing a shared deck on a live Sunday.
