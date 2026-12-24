# 02 The Fundos panel reaches the right edge

Status: done. Gustavo said on 2026-12-24 to build all tickets.
Blocked by: 01
Suggested model: Sonnet
Design: ../reference/fundos-a-docked-1-*.png, fundos-a-page-*.png, fundos-b-docked-1-*.png and
fundos-b-page-*.png (made by 01), ../notes.md. Until Gustavo picks a or b, match the layout both
share.

## What

The docked strip runs from the roteiro column to the window's right edge, and the right column ends
above it.

- `crates/patmos/src/app/view/shell.rs`, `layout`: today it cuts the right column (`monitors`) first
  and `split_fundos` then takes the bottom of the middle column. Cut the strip off everything right of
  the roteiro first, then measure the centre and the right column in what is left.
- Programa (`live_monitor`) keeps its size and place. Only `live_rows` loses height
  (`split_monitors`).
- **While a page or a topic is open** (`Centre::page`; `frame` sets it for topics too), the strip is
  not drawn. Then the right column goes back to full height, or the bottom-right corner is blank.
  `Regions::editor` stays the middle column at full height.
- While recording, the strip stays as it is today.
- Update the module comment and the docs of `Regions::fundos`, `editor` and `STRIP_H`.
- `STRIP_H` stays 176 here. Rows come in 05. The design's one-row strip is 202 tall (`../notes.md`);
  05 takes that height.
- The header must not break at the new width: `header_widths` in `view/backgrounds.rs` switches at
  1000 (`FUNDOS_WIDE`), and the strip at 1280×680 now passes it. Ticket 03 reworks the header.

## Done when

- `fundos.right() == window.right()`, folded and open, with and without the live monitor.
- Programa's rectangle is identical with the strip folded, open, and with a page open.
- At 1280×680 the strip is 1028 wide.
- `outer_rectangles_stay_put_across_content_and_busy` is rewritten for the page rule, not deleted.
  The tests that pin today's rectangles (724 and 1216 wide) and `regions_tile_the_window_and_stay_inside_it`
  are updated to the new layout and still tile the window.
- The notice bar and the library drop highlight still land in the right place.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundos` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

`layout` cuts the strip from everything right of the roteiro, then measures the centre and the
right column in what is left. Programa keeps its rectangle. Only `live_rows` lose height.
`STRIP_H` stays 176. While a page or a topic is open the strip rectangle is zero, the right
column is the full body, and `editor` is the middle column at full height. Recording keeps the
strip, now full width.

On a page the centre rectangle stays shortened so a notice still sits above the old strip line.
The page itself is drawn in `editor`.

At 1280×320 (scale 0.75) the strip and Programa leave no room for live rows. The fit test
allows that empty column. The ticket did not name this size.

`scripts/view-screenshots.sh fundos` needed a built screen. `fundos` draws the product frame
with the design fixture, states `docked-1` and `page`. PNGs are in `target/design/fundos/`.

Look, built next to `fundos-a`:

- Docked, 1280×680 and 1920×1080, pt-BR and en: the strip reaches the right edge and the right
  column ends above it. Programa keeps its place. Explained, later tickets: header is still
  today's (fold, Fundos, playlist, Imagens / Vídeos / Animados); no Gerados, search, colour,
  rows, Novo fundo or expand (03, 06, 07, 08, 09). Strip is 176, not 202 (05). Tiles are
  today's Cruz / Céu stills, not the design colours. Last tile is cut; no arrows or position
  bar (04, 05). Header did not break at the new width.
- Page, same frames and languages: matches the page references. Strip hidden, right column
  full height.

Tests that failed on the old layout and pass now: `design_window_matches_the_spec`,
`a_page_is_the_middle_column_and_moves_nothing_around_it`,
`outer_rectangles_stay_put_across_content_and_busy`, `recording_and_pages_replace_the_split`,
`regions_tile_the_window_and_stay_inside_it`,
`the_live_rows_fill_the_column_under_programa_in_every_size`,
`the_notice_sits_on_the_centre_above_the_strip`,
`toggles_change_only_the_region_the_spec_names`,
`wide_window_caps_the_columns_and_gives_the_rest_to_the_centre`,
`the_strip_reaches_the_right_edge_folded_and_open`,
`the_row_fits_five_tiles_at_1280_and_eight_at_1920`. After the layout change the live-rows
test failed at 1280×320 until it allowed the empty column.

Not verified: drag and wheel; a real operator window beyond the design harness screenshots.
