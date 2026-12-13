# 01 Shell regions

Status: open
Blocked by: 00-setup 03 (for the look check)
Design: ../reference/shell-live-pt-br-1080.png, ../reference/shell-live-pt-br-680.png, ../notes.md#regions

## What

The new layout of the operator window in `shell::regions` (`crates/patmos/src/app/view/shell.rs`).
Only the rectangles change here. The regions' contents follow in tickets 02–05.

- Run order column: `clamp(252 + (w − 1280) / 8, 252, 320)` wide, `w` in design points. It
  replaces the fixed `PANEL_W` 252. Name the consts `PANEL_MIN` 252 and `PANEL_MAX` 320.
- Right column: `clamp(304 + (w − 1280) / 8, 304, 384)`. It replaces `monitor_column_width`'s
  `/ 4` and 480. Use consts `RIGHT_MIN` 304, `RIGHT_MAX` 384 and `RIGHT_RATE` 8.
- Fundos strip: a new region, `fundos`, the centre's width and 176 tall (`STRIP_H`), at the
  bottom of the centre. It takes the place of `Regions::backgrounds`, which goes away. The
  centre split (slides 30 %, preview) uses what is above it. The notice bar sits at the
  bottom of the centre above the strip.
- Right column split: `live_monitor` (Programa) on top as today, and a new `next_monitor`
  (Próximo) under it, the same height. It is zero when it does not fit entirely.
- Top bar stays 48 (`TOP_H`).
- Visibility: the panel and live monitor toggles keep working. With the right column hidden,
  the centre and the fundos strip take its width. `Visibility::strip` (`ui_strip`) is the
  preview's Anterior / Próximo strip, not the fundos. It is unchanged here. The fundos strip
  is always there, and its fold is ticket 04.
- The draft is `crates/patmos/src/app/view/shell_design.rs`, `shell_design`. Its layout code
  and consts come across. The design screen `shell` is switched to draw the real `frame`
  with the fixture once tickets 01–05 are done (ticket 05).

## Done when

- Behaviour: `regions_tile_the_window_and_stay_inside_it` and the other region tests are updated
  for the new rectangles. A new test checks the widths at 1280 (252 / 304) and 1920 (320 / 384),
  and that `next_monitor` is zero in a window too short for it.
- Fit: the region tests pass at 1920×1080 and 1280×680.
- Look: `scripts/view-screenshots.sh shell --compare docs/design/01-shell/reference`. The
  column edges and the strip's top edge match the references at both sizes. List every
  difference below.
- `scripts/check.sh` passes.

## Notes from implementation
