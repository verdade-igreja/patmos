# 88 The scroll bar of Fundos stands beside the rows

Status: built
Priority: P2
Size: S
Blocked by: none (35 also changes this bar: make it thin there, in its new place)
Design: asked for by the owner, no draft

## Problem

Asked for by the owner, 2026-12-27: "why the scroll bar of the fundos is horizontal instead of vertical if the rows flow vertically? change it."

The first strip had one row of tiles that ran sideways (01-shell/04), and the bar lay under it. The tiles became a grid of rows that goes up and down, with ↑ and ↓ at the right, and the bar stayed where it was: it lies across the bottom, and dragging it sideways moves the rows up and down.

## What

- The bar stands at the right of the tiles, between ↑ and ↓, and its thumb goes down as the rows go up. Dragging, a click on the track, the arrows and the wheel all move the same row.
- The room of the old bar goes back to the strip: the same rows of tiles in less height.
- With nothing to scroll the bar keeps its room and paints no thumb.

## Done when

- Tests: a drag down shows later rows and a drag sideways does nothing; bar, arrows and wheel share the first row; the rectangles do not change with 0, 3 and 60 tiles, folded, open and expanded, with 1, 2 and 3 rows.
- No other horizontal bar moves something up and down.
- Look: PNGs before and after at 1280×680 and 960×510, folded, one row, three rows and expanded.
- `scripts/check.sh` passes.

## Notes from implementation

- The bar has the column of ↑ and ↓, which was empty between them, so no tile gets narrower. The strip is 22 px shorter at scale 1, and the slides and the live rows get that height.
- `position_bar` of the kit is upright now; nothing else used it. ↑ and ↓ move it when it has the keyboard, in place of ← and →.
- The thumb is painted 8 px wide in the same 16 px that grab it: half of the thinner bar asked for in 35. With everything in view nothing is painted.
- Pictured with the looks at 1920×1080, 1280×680 and 960×510 with one row; more rows and the expanded strip are covered by the tests of rectangles.
- No other bar moves something up and down by going sideways: this widget had only this use.
