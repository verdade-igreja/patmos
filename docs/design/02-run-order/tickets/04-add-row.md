# 04 One way to add: the "Adicionar" row

Status: open
Blocked by: 03
Design: ../reference/run-order-states-pt-br-1080.png (columns 1, 4 and 5), ../notes.md#adding

## What

In `crates/patmos/src/app/view/run_order.rs`: `shapes`, `place`, `loose_visible` and the
painter. The draft is `add_row` and the end of `rows` in `run_order_design.rs`.

- **Where:** in Montar only, one add row `RUN_ADD_H` = 26 tall after the last item of each open
  section (after the header when the section is empty), and after the last row of a free run
  order. A folded section has none. Indented like the section's items. `RUN_ROW_GAP` around it.
  `RowShape::add` becomes real; `place` already reserves `Placed::add`.
- **Look:** a 1 px dashed outline `border.control` (dash `RUN_DASH` = 3, gap `space::XXS`),
  `Icon::Plus` in a `RUN_TILE` wide slot `space::SM` from the left, then "Adicionar" / "Add"
  (`run-add`), small semibold, `text.soft`. Hover: `surface.hover` fill. It is a button
  (`Sense::click`, keyboard focus, widget info).
- **Press:** opens today's add menu (Música, Mídia, Slide) under the row and pushes
  `Intent::Add { section, library }` as `section_plus` does; `section` is `None` in a free run
  order. In the Avisos section (`row.special`) it opens the announcements sheet instead: a new
  `Intent::OpenAnnouncements`, handled in `run_column.rs` with `open_announcements(None)`.
- **Empty event:** the hint, then one add row (`section: None`).
- **Remove** `section_plus`, `add_buttons`, `RUN_ADD_MENU_W` if unused, and the plus slot in
  `row_parts`.
- File drops into a section keep working; the add row belongs to its section's drop region.

## Done when

- Behaviour: `shapes`/`place` tests: an add row per open section in Montar, none when folded,
  none in Rodar, one for a free list and for an empty event. Headless: a pick in the menu pushes
  `Add` with the right section; the Avisos row pushes `OpenAnnouncements`.
- Fit: the add rows fit at 252 wide in both languages.
- Look: `scripts/view-screenshots.sh run-order-built`; columns 1, 4 and 5 match. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation
