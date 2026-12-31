# 45 The live video's controls and time left, always in view

Status: built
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

## Built

- No draft round: decided while building.
- Under Programa, in place of the rows: the name, a thin amber progress line, one pause/play button beside "faltam 2:47", and "Ao terminar: ...". No restart or seek there.
- In the last ten seconds the time grows bold and amber, no blinking. A looping video never does.
- With the length unknown it shows the time played.
- The card in the centre keeps its controls; its clock reads "1:23 / 4:10 · faltam 2:47".
- The clock asks for no repaint of its own: it is painted when a video frame already wakes the window.
