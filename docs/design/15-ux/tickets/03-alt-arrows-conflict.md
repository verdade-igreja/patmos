# 03 Alt + ↑/↓ on a run-order row moves the live slide

Status: open
Priority: P1
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

The run order uses Alt + ↑/↓ to move the focused row (`view/run_order.rs:2407`). The live song uses the same keys (`take_slide_keys`, `app/keys.rs`), runs first, and eats them. So reordering by keyboard does not work unless a video is live, and the press changes the slide on the wall instead.

## What

- Reordering a focused row becomes Ctrl/Cmd + ↑/↓. Alt + ↑/↓ always means the live slide.
- The row menu shows the new keys beside "Subir" and "Descer".

## Done when

- A test through the whole app frame, not only the view: with a song live and a row focused, Ctrl + ↓ moves the row and leaves the slide; Alt + ↓ moves the slide and leaves the row.
- `scripts/check.sh` passes.

## Notes from implementation
