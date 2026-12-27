# 04 "Desfazer" for everything that can be reversed

Status: open
Priority: P1
Size: L
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

ui-guidelines §8 says a reversible action happens at once and the notice bar offers "Desfazer", with Ctrl+Z. That is not built outside the song page, the text look and the fundo editor. Today these are lost for good on one click: a run-order item (with its settings), a checklist line. Delete on a focused row removes it without asking.

## What

- One undo stack in the app for the open run order: remove, move, add, rename and settings of an item, a section or a checklist line. Deck images are undone in ticket 53, which moves decks out of the run order.
- After a removal the notice bar says what went ("Quão grande é o meu Deus saiu do roteiro") with "Desfazer". Ctrl/Cmd+Z does the same when no text field has the focus.
- Removing a section stops asking: the undo replaces the question. Removing the item on air still asks.
- Undo of a removal restores the same place, version, model, background and timings.
- Undo never puts anything on air (the reset in ticket 02 is the one exception).

## Done when

- One test per action: do, undo, compare the stored run order.
- Undo after opening another run order does nothing to either one.
- A locked run order refuses the undo with its usual notice.
- `scripts/check.sh` passes.

## Notes from implementation
