# 14 F keys are lit only when they do something

Status: built
Priority: P2
Size: S
Blocked by: 01
Design: none needed; words, behaviour or an existing widget

## Problem

"Tirar anúncios" (F6) and "Congelar" (F5) are always lit, even with nothing on the wall (`shortcut_specs`, `view/top_bar.rs`). "Dimmed, never gone" only works if lit means "this works".

## What

- F6 is dimmed with no announcement on air. When one is on, the label counts them: "Tirar anúncios (2)", in a reserved width.
- F5 is dimmed with nothing on the output, unless it is frozen: lifting a freeze always works.

## Done when

- Tests for each state, and the rectangles stay the same.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- F6 is dimmed with no announcement on air. With some, it reads "Tirar anúncios (N)", in a width
  that holds two digits.
- F5 is dimmed with an empty output and not frozen. The F5 key then does nothing too, on both
  windows. Recording keeps both dimmed, as before.
