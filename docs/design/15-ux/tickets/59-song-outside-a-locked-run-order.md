# 59 Show a song outside a locked run order

Status: open
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

With the run order locked, the mode made for running the service, a song outside it cannot go on air. "Mostrar agora" opens it, but a click on a slide first adds it to the run order (`activate_row`, `app/slide_list.rs`), the lock refuses, and only a notice appears. That is task 5, in the moment it is needed.

## What

- With the run order locked, the song goes on air without joining the run order, marked "Fora do roteiro". Anterior, Próximo, section keys, Preto, the phone and the editing of a slide work as for any song.
- Unlocked, it joins the run order as today.
- After a crash it can be offered again like an item (ticket 48).

## Done when

- Tests: locked and unlocked, from the mouse and the phone; the stored run order does not change while locked.
- Going from it to a run-order item and back works.
- `scripts/check.sh` passes.

## Notes from implementation
