# 78 The checklist grows up, without scrolling

Status: built
Priority: P2
Size: S
Blocked by: none
Design: direct

## Problem

Asked for by the owner, 2026-12-27: "the checklist panel should extend up with no scrolling."

The checklist opens upward from the bottom bar, inside a scroll area limited to 60% of the window (`CHECK_POP_SHARE`, `popup` in `view/run_order/checklist.rs`). Its height comes from what the area measured on the frame before, so it can also scroll while there is room above. A checklist that hides items is one where something gets forgotten.

## What

- The panel is as tall as its items and its field, and grows up from the bottom bar, over the run order.
- It may use all the height up to the top bar. The height is worked out from the number of items, not from the frame before, so it is right on the first frame.
- It scrolls only when the list is taller than that. The field to add an item then stays in view, at the bottom.
- The bottom edge never moves. An item added or removed changes only the top edge.

## Done when

- Tests: 1, 8 and 20 items at 1920×1080 show every row on the first frame, with no overflow; a list taller than the window at 1280×680 scrolls with the field in view; the bottom edge stays in place when an item is added.
- Look: `scripts/view-screenshots.sh` PNGs before and after, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Built as written. The list grows upward from the bottom bar with the items, and scrolls only when it would pass the top bar.
