# 02 F1 must not end the show by accident

Status: open
Priority: P1
Size: S
Blocked by: 04
Design: none needed; words, behaviour or an existing widget

## Problem

F1 is "Help" in most programs. In Patmos it is "Reiniciar": `reset_presentation` (`app/mod.rs:2015`) takes the live item off, stops announcements and lifts the freeze, at once, with no way back. It is also the first key in the bar, always lit, next to the safe ones. A volunteer looking for help empties the wall.

## What

Decided by the owner, 2026-12-27: F1 is help.

- F1 opens the shortcuts page (ticket 30). Until that page exists, F1 does nothing.
- The reset stays a bar button without a key, called "Encerrar" ("End"). It stays at the left end, away from Anterior and Próximo, which ticket 09 puts at the right end.

"Desfazer" on the notice bar puts the same item and slide back on air (ticket 04).

## Done when

- A single F1 press never changes the output, from either window.
- After a reset, "Desfazer" brings back the item, the slide, the clear flags and the announcements.
- `scripts/check.sh` passes.

## Notes from implementation
