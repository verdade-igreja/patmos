# 01 Shell regions

Status: done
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

`shell::regions` now uses the draft's column formula and consts (`PANEL_MIN` 252, `PANEL_MAX` 320, `RIGHT_MIN` 304, `RIGHT_MAX` 384, `RIGHT_RATE` 8, `STRIP_H` 176). `Regions::backgrounds` is gone. `fundos` is the centre's width and 176 tall, under the centre; the centre split and the notice use what is above it. `next_monitor` is the same height as `live_monitor` and is a zero rect when that second slot does not fit. The panel and live-monitor toggles still hide those columns; with the right column hidden, the centre and the fundos strip take its width. `Visibility::strip` does not move anything. The backgrounds panel is still drawn, in `fundos`, and nothing is painted in `next_monitor`. A library drop now hits the strip, because that is where the panel is.

Look. `scripts/view-screenshots.sh shell --compare docs/design/01-shell/reference` pairs all four PNGs. Each one is pixel-identical to its reference. The `shell` screen still draws the draft, so that check does not show this ticket's frame. The built frame is `scripts/view-screenshots.sh main`: `target/design/main/main-live-pt-br-1.png` (1280×680) opened next to `docs/design/01-shell/reference/shell-live-pt-br-680.png`.

Edges at 1280×680, sampled on both PNGs:

- Run order / centre: both change colour across x=251 and x=252 (y=80, y=200, y=400, y=520).
- Right column: both change colour at x=976 (centre at x=975). On the reference, x=976 is the 1 px `border.subtle` line (35, 38, 46). On the built frame it is the column fill (14, 16, 20), because that line is ticket 05.
- Fundos top: both change at y=504 (y=503 is still the centre). On the reference, y=504 is the 1 px `border.subtle` line on the strip. On the built frame it is `surface.panel` (20, 22, 27), because that line is ticket 04. The old panel's 8 px padding then puts its first control at y=512.

The main screen does not draw 1920×1080 (its frames are 1280×680 and 960×510). At 1920 the tests check 320 / 384, a 1216-wide centre and a strip whose top is y=904. The 1080 reference matches the draft, which is pixel-identical.

Differences, all in contents that tickets 02–05 own:

- Top bar is still today's: the logo, the seven root menus, "No ar: Grande é o Senhor", and the old shortcut cluster. The reference has the word "Patmos", one folded Menu button, the amber "AO VIVO" pill, "Grande é o Senhor  2 / 3", and the seven shortcut buttons on the right. Ticket 02.
- The event header is still today's toolbar: "Culto de domin…", "13/12/2026 · 4 itens", and the five icon buttons, including the red close. The reference is the event name and a "⋯" button. Ticket 03.
- The right column draws only today's live monitor ("Ao vivo · 1920×1080", black picture). `next_monitor` is (976, 272, 304×224) and nothing is painted there, so from y=272 down the column is empty black. The reference paints Programa with a 2 px emphasis outline, Próximo under it, and the divider on x=976. Ticket 05. The picture is black because this harness has no output texture; the draft paints the slide text itself.
- The fundos rectangle is (252, 504, 724×176), and it still draws today's backgrounds panel: the "Culto" playlist, Imagens / Vídeos, and the footer (Preencher / Ajustar / Esticar / Original, Publicar / Despublicar). No "Fundos" header, no fold button, no tile row. Ticket 04.
- The preview's Anterior / Próximo strip and the transport (Normal / Rápido, the model menu) are unchanged and sit in the shortened centre, just above the strip, as in the reference. The red "AO VIVO" on the run-order row and the green one on the slide card are in both images; notes.md leaves them to parts 02 and 03.

`next_monitor` is zero at 1280×400 (one slot is 190.5 points, the body is 364). It still fits at 1280×560, where the second slot ends near y=440. Ticket 05's "skipped in a 1280×560 window" does not match this geometry.
