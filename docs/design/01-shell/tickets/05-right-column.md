# 05 Right column: Programa and Próximo

Status: done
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

- Right column, all four PNGs (`shell-live-pt-br-1080`, `shell-live-pt-br-680`, `shell-live-en-1080`, `shell-live-en-680`): the Programa and Próximo pictures are the slot fill `(14, 16, 20)` with no slide text. The reference paints the current slide and the next slide in white on black `(0, 0, 0)`. The design harness has no output texture, and `draw` does not paint into the rects `frame` returns.
- Fundos strip, all four PNGs: the header matches. The tiles are empty `surface.panel` `(20, 22, 27)` with their names. The reference paints gradient stand-ins. The fixture has no tile pixels. Part 04.
- Top bar, `shell-live-en-1080` and `shell-live-en-680`: four shortcut captions differ, the ones ticket 02 already listed. F1 is "Reset" (reference "Restart"), F3 "Hide all" ("Black"), F4 "Hide background" ("Clear bg"), F6 "Stop announcements", ellipsized ("Clear notices"). On the 1080 frame the F6 glyphs cross the column edge (x 1684–1787, y 24–33). Part 02.
- Top bar, `shell-live-pt-br-1080` and `shell-live-pt-br-680`: the only difference is F3, "Esconder tudo" where the reference says "Preto" (1080: x 1350–1425, y 24–31; 680: x 710–785). Part 02.
- Run order, all four PNGs: one row at y=94 under the event header is the body colour `(14, 16, 20)`. The reference is `(35, 38, 46)` (318 pixels on the 1080 frames, 250 on the 680 frames). Part 03.
- Right column otherwise matches on all four: the column width, the 1 px left line (`(35, 38, 46)` at x=1536 / x=976), the headings "Programa" / "Program" and "Próximo" / "Next", Próximo at the same size (it fits at 680), the 1 px Próximo outline, and the empty space below. The 2 px amber outline matches after the stroke below (0 mismatched amber pixels).
- Próximo shows the empty picture for an item that is not a song, and when nothing is open. Only a song has a next slide.
- The live heading is `monitor-program` ("Programa" / "Program"). It no longer includes the output size ("Ao vivo · 1920×1080" / "Live · 1920×1080"). The `live` key is kept. The references already say Programa / Program.
- Programa's outline is stroked on `picture.expand(1.0)`, 2 px `theme.emphasis`, outside, so the line sits one point clear of the picture, where the reference draws it. Próximo is stroked on the picture itself, 1 px `border.control`, outside.
- The space under the monitors is filled `surface.bg`. The central panel has no frame and the window clear is black, so an unpainted gap would be black. The notes' Open stays open: that space is empty until a later part decides (clock, timer, stage notes, or the notice queue).
- At 1280×480 the window scales to 0.75, so both slots still fit and Próximo is drawn. Próximo is absent at 1280×400. The fit line above assumes scale 1. The screenshots are 1920×1080 and 1280×680, where Próximo fits.
- **Open:** in preview mode, when `self.preview` is a detour or is not the row Programa is outputting, should Próximo follow that preview, follow the output, or stay the row after `chosen`? The code keeps Próximo as the row after `chosen`.
