# 53 A deck must not vanish from the library

Status: open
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
