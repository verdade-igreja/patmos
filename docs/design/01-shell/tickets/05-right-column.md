# 05 Right column: Programa and Próximo

Status: open
Blocked by: 01, 02, 03, 04
Design: ../reference/shell-live-pt-br-1080.png, ../reference/shell-live-pt-br-680.png, ../notes.md#right-column

## What

The two monitors in the right column, and the switch of the design screen to the real view.

- `live_monitor` keeps today's monitor (`monitors::show`), with the heading "Programa" /
  "Program" and a 2 px `theme.emphasis` outline outside the picture.
- `next_monitor` draws the next slide of the open item with the same monitor code, heading
  "Próximo" / "Next", and a 1 px `border.control` outline. It is the slide after the chosen
  one; with none (last slide, nothing open), it shows the empty picture and keeps its
  rectangle. It is drawn only when `next_monitor` is not zero (ticket 01).
- The space under Próximo stays empty (`surface.bg`). **Open** in the notes.
- A 1 px `border.subtle` line on the column's left edge.
- Then switch `crates/patmos/src/app/design/shell.rs` to draw the real `shell::frame` with
  the fixture, and delete `shell_design.rs` and its re-export. From then on the `shell`
  design screen shows the built result.

## Done when

- Behaviour: tests that Próximo shows the slide after the chosen one, the empty picture on
  the last slide, and that both monitor rectangles are the same in either case.
- Fit: both monitors fit at 1280×680; Próximo is skipped in a 1280×480 window (two 224-point slots need a 496-point-tall window at 1280).
- Look: `scripts/view-screenshots.sh shell --compare docs/design/01-shell/reference` now
  renders the real view. Open all four pairs and list every difference below, for the whole
  window, not only this column.
- `scripts/check.sh` passes.

## Notes from implementation
