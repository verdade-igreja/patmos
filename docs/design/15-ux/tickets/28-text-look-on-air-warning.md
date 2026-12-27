# 28 Say when an edit changes the wall

Status: open
Priority: P2
Size: S
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Aparência da letra and the song page save by themselves and the live output follows at once. Dragging "Tamanho" to try something resizes the text in front of the audience. That is useful for a quick fix, but nothing says it is happening ("Visible modes").

## What

- When the look or the song being edited is on air, the page's header carries the amber tag "No ar: muda na tela da igreja".
- In Aparência da letra a switch beside it, "Mudar só quando eu terminar", holds the live output on the old look until "Pronto". Off by default, and forgotten when the page closes.

## Done when

- Tests: the tag for a look used by the live item, directly and through the run order; the held output changes once, on "Pronto".
- Ctrl+Z still works in both modes.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
