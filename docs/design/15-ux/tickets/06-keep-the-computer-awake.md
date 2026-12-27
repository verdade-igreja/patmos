# 06 The computer must not sleep during a service

Status: open
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

Nothing in the code asks the system to stay awake (no inhibit, no `SetThreadExecutionState`). During a long sermon with one still slide, the screen saver or sleep can reach the projector.

## What

- While the projection is shown, hold a "display on" request: Windows `SetThreadExecutionState`, macOS an IOKit assertion, Linux the desktop portal or logind inhibit.
- Release it when the projection is hidden (F7) or Patmos closes. A failure is logged, not shown.

## Done when

- A test on a fake system layer: held with the projection, released without it and on exit.
- By hand, with a 1-minute screen timeout, on each system that is available. Write down which were done.
- `scripts/check.sh` passes.

## Notes from implementation
