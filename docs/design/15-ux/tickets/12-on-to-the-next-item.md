# 12 Go to the next run-order item from the keyboard

Status: built
Priority: P2
Size: M
Blocked by: 09, 10
Design: none needed; words, behaviour or an existing widget

## Problem

Próximo stops on the last slide of a song and nothing happens. To start the next item the operator reaches for the mouse, finds the row and then the slide. This happens at every change in the service. No command for it exists.

## What

Decided by the owner, 2026-12-27: a key of its own.

- Ctrl/Cmd + → opens the next item and selects its first slide, not on air. Enter puts it on air. The bar and the "Fim da música" row (ticket 10) show the key. Ctrl/Cmd + ← goes back.
- Próximo on the last slide still stops there.

Never put the next item on air with a single repeated press: an extra tap at the end of a song must not show the next one. Skip section headers and announcements.

## Done when

- Tests: from a song, a deck and a video; over a section header; at the end of the run order.
- No single key press changes the wall.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- Ctrl/Cmd + → and ← open the next and previous item with its first slide chosen; Enter puts it
  on air. They count from the open item, or from the live one with nothing open.
- Section headers and announcements are passed over. At either end nothing happens.
- On the last slide Próximo stays dimmed but its key cap reads "⌘ →" / "Ctrl →", and the row
  under Programa says "Fim da música · ⌘ → próximo item".
- A key held down opens one item. Text fields keep these arrows for themselves.
