# 02 The Fundos panel reaches the right edge

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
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
