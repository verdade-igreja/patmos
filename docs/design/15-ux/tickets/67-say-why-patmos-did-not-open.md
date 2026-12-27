# 67 Say why Patmos did not open

Status: open
Priority: P2
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

When Patmos is already open, only Windows shows a message (`die`, `patmos/src/main.rs`). On Mac and Linux the text goes to a terminal nobody sees. When the graphics cannot start, no system shows anything. The volunteer clicks the icon and nothing happens.

## What

- Opening Patmos a second time brings the open window to the front. Where that is not possible, a message says it is already open.
- Any other failure to start shows a message on all three systems, in plain words, with the place of the log.

## Done when

- Tests: the text for each failure.
- By hand on each system that is available. Write down which.
- `scripts/check.sh` passes.

## Notes from implementation
