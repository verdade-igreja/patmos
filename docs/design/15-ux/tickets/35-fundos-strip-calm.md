# 35 A calmer Fundos strip

Status: built
Priority: P2
Size: S
Blocked by: 15
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The strip's header has eight controls in one row for a job done a few times per service. When everything fits, it still draws a thick grey bar across the window and two dimmed arrows, the heaviest shape on the main screen, for nothing.

The actions of a tile (preview, how it fills the screen, edit, delete) are only behind a right click, which nothing on the tile shows.

## What

- A tile shows the "⋯" of the run-order rows while the pointer is on it, in room it always has. It opens the right-click menu.
- Hide the bar and arrows' paint, keeping their room, when everything fits.
- "1 linha" goes into a "⋯" with "Novo fundo", leaving tabs, collection, search, colour, "⋯" and expand.
- The bar is as thin as other scrollbars, and grows under the pointer in its reserved room.

## Done when

- The Still tests pass with 0, 3 and 60 tiles.
- Every action is still at most two clicks away.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Built 2026-12-27 in the header of 89, which wins where the two differ: the header keeps "Novo fundo", and "1 linha" is in "⋯" only in a narrow strip.

- A tile and a fundo animado show "⋯" under the pointer. It opens the right-click menu and puts nothing on air. Its corner is always free, so the tag "roteiro" stands left of it.
- The bar went upright and thin with 88. The two arrows now paint nothing either when everything fits, and keep their room.
