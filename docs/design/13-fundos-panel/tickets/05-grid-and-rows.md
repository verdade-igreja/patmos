# 05 Tile grid with rows, arrows and the position bar

Status: done. Gustavo said on 2026-12-24 to build all tickets.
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

Tiles are a whole-tile grid. `grid` in `view/backgrounds.rs` takes the area, count, rows shown
and first row, and returns the visible rectangles and the last first row. Files and looks share
it. Up and down `IconButton`s, the wheel, and the kit position bar move the same first row.
The rows button opens a kit `Menu` of 1 to 4. Saved as `ui_fundos_rows`, default 1. Shown rows
are the lower of the saved number and what the strip rectangle holds. The saved number stays
when the window is small. `split_fundos` uses the shown rows. Strip heights 202 / 330 / 586.
1280×680 fits 2 rows. Changing tab, playlist or folding goes to the first row. A resize keeps
the first visible tile. The drop slot lands on a visible grid cell. No new keyboard shortcut.

`scripts/view-screenshots.sh fundos` writes `target/design/fundos/fundos-<state>-…`. Each
built PNG was opened next to the matching `fundos-a` reference.

Look, built next to `fundos-a`:

- Docked-1, 1280×680 and 1920×1080, pt-BR and en: one row of whole tiles, 5 at 1280 and 8
  at 1920. Rows button "1 linha" / "1 row". Arrows on the right, up disabled. Position bar
  under the tiles. Cruz / Cross has the amber outline. Explained: search, colour and expand
  stay empty (06, 07, 08). Image tiles are pending grey swatches; the design paints invented
  colours. Real thumbnails were not in this ticket.
- Docked-2, same frames and languages: two rows, button "2 linhas" / "2 rows". Matches the
  grid, arrows and bar. Same later-ticket gaps and pending swatches.
- Docked-4 at 1920×1080: four rows, 8 tiles a row, button "4 linhas" / "4 rows". Matches.
  Same later-ticket gaps and pending swatches.
- Docked-4 at 1280×680: two rows shown, button still "4 linhas" / "4 rows", as the design
  says. Same later-ticket gaps and pending swatches.
- Animados: playlist slot empty, grid of the stock book, Raios de luz / Light rays live with
  the amber outline. Same later-ticket gaps. Explained: some look names carry a star the
  design drawings do not; that is the product look caption, not this ticket.
- Gerados: tab and playlist show, grid empty, arrows and bar dimmed. The twelve stills are
  ticket 09. Programa still says Noite / Night from the fixture. Same later-ticket header gaps.
- Page: strip hidden, right column full height. Matches the page references.

Choices the ticket did not name: the view reads shown rows from the strip rectangle the
shell already sized. Browse memory stores `first_tile` so a resize keeps that tile. Wheel
sign is `-delta.y`; a trackpad's Point steps add up to one row. Rows-menu greying assumes
Programa is on. The built fixture feeds the 32 design names with pending swatches.

Tests that failed on the old strip and pass now: `the_grid_fits_five_tiles_at_1280_and_eight_at_1920`,
`the_grid_places_whole_tiles_and_reports_the_last_first_row`,
`an_arrow_moves_one_row_and_is_disabled_at_the_ends`, `bar_wheel_and_arrows_share_the_first_row`,
`a_trackpad_adds_small_wheel_steps_into_one_row`, `a_resize_keeps_the_first_visible_tile_in_view`,
`changing_tab_playlist_or_folding_goes_back_to_the_first_row`,
`the_drop_slot_stays_on_a_visible_cell`,
`the_tile_and_look_menus_stay_inside_the_window_for_the_four_corner_tiles`,
`a_shift_click_on_another_row_still_names_a_range`,
`the_rows_menu_asks_for_a_choice_and_greys_what_does_not_fit`,
`two_rows_show_ten_tiles_at_1280`, `strip_heights_follow_the_shown_rows_and_keep_the_minima`,
`fundos_rows_survive_a_restart_and_an_unreadable_value_falls_back_to_one`,
`range_and_select_all_follow_the_list_across_rows`,
`a_full_fundos_grid_lands_on_the_last_visible_slot`,
`a_full_fundos_row_lands_on_the_last_visible_slot`. Layout tests that expected strip height
176 now expect 202. `laptop_window_scales_from_the_shorter_side` expected graph height 94
and now expects 88, because the taller strip shortens the song body.

Not verified: a live drag of the bar, the wheel, or the rows menu in a running operator
window; real thumbnail pictures; pixel compare of the PNGs (the orchestrator does that).
