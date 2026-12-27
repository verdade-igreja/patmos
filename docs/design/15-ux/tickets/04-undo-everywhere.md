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

The app keeps one undo stack in memory, newest last, capped at 100. Each step is a run-order snapshot, a library deck, the show Encerrar took off, or a discarded fundo draft. Ctrl/Cmd+Z always takes the top. A run-order step on top that matches what is stored, such as deleting a song that was in no run order, is skipped, so one Ctrl+Z always undoes something. The notice action belongs to the step it announced: a later step hides it. The bar has one button: "Voltar ao ar" after a crash wins, then "Usar como tela da igreja" on its own notice, then "Desfazer", then "Mostrar na pasta". Opening another run order drops every step except a discarded fundo draft. The stack is not written to disk.

A run-order snapshot restores item ids, so place, version, model, background and timings come back. A row whose song, media, announcement or deck is gone is left out. A missing version, template or background becomes none. A restore that still fails drops the step. A locked run order refuses with its usual notice and keeps the step. An undo that would take the live item out of the run order does not happen: the notice says "Este item está no ar" and the step stays. Undo does not put anything on air, except Encerrar (ticket 02).

After a removal the notice bar says "{name} saiu do roteiro" with "Desfazer". Ctrl/Cmd+Z undoes when no text field has the focus, and not on the song page, the text look or the fundo editor, which keep their own undo. Removing a section no longer asks. Removing the item on air still asks.

Every library call that changes `items` or `event_checks` of the open run order, and whether it pushes a step:

- Add songs, media or decks from the library (`add_picks`, including a drop and an import onto the run order): one step for the whole pick, including the moves that place the rows.
- Add a picked deck, or several decks from one import (`add_picked_deck`, `After::NewDeck`): one step, including the place move.
- Append a song from the song list, the phone (`AddSong`) or a new song: one step. Emet appends every missing song as one step.
- Append-then-live from the slide list: one step.
- Move, remove, rename a section, add a section: one step each. `place_added_items` moves rows that an add already snapshotted, so it does not push a second step.
- Checklist add, tick and remove: one step each.
- Item text model, item background cleared, video end, video volume (written once when the slider is released), item arrangement and restore: one step each.
- Section autoplay settings: one step per change.
- Recording that writes an item's timings: one step. Song-scope timings are not in the run-order snapshot.
- Prune of item timings after a song edit: one step, and only when the stored run order changed.
- Add an announcement to the run order: one step. Adding it can also create the Anúncios section.
- Delete a song, a media file, an announcement, a version or a template: one step, because those deletes change the open run order.
- Deck interval and loop: one run-order step. A deck name or image edit is a deck step (ticket 53), not a second run-order step. "Só neste roteiro" is one run-order step.
- Delete a library deck: a deck step. A deck that is on air asks first, with the same question as removing a live item, then ends it.

These do not change `items` or `event_checks` of the open run order, so they push no step: the song's own text model, the run order's background, overwriting a run template, duplicating a deck, choosing a version on the song page (that only marks the version to add), and opening or creating another run order.

Checked by test: undo of a removal (place, version, model, background, timings), a move, an add, a rename, an item setting, a section setting and a checklist line; undo after opening another run order; a locked run order refusing undo with the usual notice; a section removal without a question; the live item still asking; undo not putting the removed live item back on air; a later move taking the removal notice action away; Ctrl+Z after a deck edit or a discarded fundo draft undoing the later move; one deck image edit as one undo; undo of an add whose item is on air refused and kept; undo after a song was deleted not sticking.

Not checked: a real projector, Windows, Mac, or a volunteer using Ctrl+Z on a live Sunday.
