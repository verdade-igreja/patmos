# 05 Tile grid with rows, arrows and the position bar

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 03, 04
Suggested model: Opus (the hardest slice)
Design: ../reference/fundos-a-docked-1-*.png, fundos-a-docked-2-*.png, fundos-a-docked-4-*.png
(and the `fundos-b-` twins if Gustavo picked `b`), ../notes.md.

## What

The tiles become a grid of whole tiles in rows, moved one row at a time.

- One pure function: area, tile count, rows shown and first row in; visible tiles with their
  rectangles, and the last possible first row, out. It replaces both sideways `ScrollArea`s in
  `crates/patmos/src/app/view/backgrounds.rs` (`tiles` and `looks`) and `tile_row`. Files and looks use
  the same grid.
- **Arrows:** up and down `IconButton`s in a column on the right. One click is one row. Disabled at the
  ends, same rectangles. **Wheel:** one notch is one row; add up a trackpad's small steps.
  **Position bar** (04) under the tiles. All three move the same first row.
- **Rows button:** "1 linha ▾" in the header opens a kit `Menu` with 1 to 4. New key `ui_fundos_rows` in
  `app/ui_state.rs`, default 1. Shown rows are the lower of the saved number and what fits. The saved
  number is kept when the window is small. Choices that do not fit are greyed out.
- **Height:** `split_fundos` in `view/shell.rs` takes the shown rows. The strip stops growing before the
  centre or Programa goes under its minimum height (numbers in `../notes.md`).
- Changing tab, playlist or folding: go to the first row. A resize keeps the first visible tile in
  view.
- Paint and interact only with visible tiles. No new keyboard shortcut: the arrows, Page Up / Down,
  Space, 1–9, F1–F7, Alt+↑ / ↓, Ctrl+F and Ctrl+A are taken.
- The drop highlight: `drop_slot::Slot::FundosTile` places the landing slot in one endless row. Make
  it land on a visible slot of the grid.

## Done when

- An arrow moves exactly one row and is disabled at the ends. Bar, wheel and arrows always agree.
- The first visible tile stays in view through a resize.
- The centre and Programa keep their minimum heights with 4 rows chosen, at 1280×680 and 1920×1080.
- The landing slot is visible with one tile, a full row, and a full grid.
- The tile and look menus stay inside the window for the four corner tiles.
- The rows choice survives a restart, also after a start in a window too small for it.
- `the_row_fits_three_tiles_at_1280_and_six_at_1920` is replaced by the grid's counts from the design:
  5 whole tiles a row at 1280 and 8 at 1920. Strip heights 202 / 330 / 586. 1280×680 fits 2 rows.
- Range selection (Shift) and Ctrl+A still follow the list's order across rows.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundos` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
