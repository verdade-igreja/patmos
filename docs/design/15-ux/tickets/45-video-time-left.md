# 45 The live video's controls and time left, always in view

Status: open
Priority: P2
Size: M
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The video's clock, pause and seek exist only on its own card in the centre. When the operator opens the next song to prepare it, they vanish: under Programa there is only the video's name. And the clock counts up ("1:23 / 4:10"), while the question in a booth is "how long until it ends?".

## What

- While a video is live, the space under Programa shows its name, a thin progress line, pause, and the time left ("faltam 2:47"), whatever the centre shows.
- In the last 10 seconds the time turns strong, with no blinking. "Ao terminar: volta ao fundo" sits under it.
- The card in the centre keeps its controls and also shows the time left.

## Done when

- Tests: playing, paused, looping, unknown length, with another item or a page open.
- The clock does not lay out the rest of the window again (docs/speed.md §3).
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
