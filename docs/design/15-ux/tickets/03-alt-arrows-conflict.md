# 03 Alt + ↑/↓ on a run-order row moves the live slide

Status: built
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

A focused run-order row now moves with Ctrl/Cmd + ↑/↓. Alt + ↑/↓ stays with the live slide, which `take_slide_keys` still takes first. The row menu shows "Ctrl ↑" / "Ctrl ↓" beside Subir and Descer, and "⌘ ↑" / "⌘ ↓" on a Mac. Those hints are literals, like the other menu keys, so the i18n catalogs did not change.

Tests: `ctrl_arrows_move_the_focused_row_and_alt_arrows_move_the_live_slide` (whole app frame: song live, row focused). `everything_works_from_the_keyboard` now expects Ctrl/Cmd arrows and asserts Alt+Down does not move the row. `montar_ends_each_menu_with_up_down_and_remove_and_rodar_leaves_them_out` asserts the new key hints on Subir and Descer.

Not checked: a real projector, Windows, Mac, or a volunteer at a live event. The menu was not compared with a screenshot; the ticket has no reference PNG. `scripts/check.sh` passed.
