# 04 "Desfazer" for everything that can be reversed

Status: built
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

The open run order now keeps an undo stack in memory. Each reversible change snapshots the stored run order first. Undo restores that snapshot, including item ids, so place, version, model, background and timings come back. The stack is dropped when another run order opens. It is not written to disk.

After a removal the notice bar says "{name} saiu do roteiro" with "Desfazer". Ctrl/Cmd+Z undoes when no text field has the focus, and not on the song page, the text look or the fundo editor, which keep their own undo. Removing a section no longer asks. Removing the item on air still asks. Undo does not put anything on air.

Deck image edits already snapshot the run order, so Ctrl+Z can reverse them here. Ticket 53 still owns the library deck and its own "Desfazer" notices.

Checked by test: undo of a removal (place, version, model, background, timings), a move, an add, a rename, an item setting, a section setting and a checklist line; undo after opening another run order; a locked run order refusing undo with the usual notice; a section removal without a question; the live item still asking; undo not putting the removed live item back on air.

Not checked: a real projector, Windows, Mac, or a volunteer using Ctrl+Z on a live Sunday.
