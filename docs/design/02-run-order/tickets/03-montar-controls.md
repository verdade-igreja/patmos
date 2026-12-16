# 03 Montar shows its controls; Rodar hides them

Status: open
Blocked by: 02
Design: ../reference/run-order-states-pt-br-1080.png (column 1 against column 2), ../notes.md#two-modes-montar-and-rodar, ../notes.md#rows

## What

Replace the hover-only controls of `crates/patmos/src/app/view/run_order.rs` with controls
that are always in sight while the run order is open. The draft is `item`, `section` and `grip`
in `run_order_design.rs`.

- **Grip, Montar only:** six dots in the `RUN_GRIP_W` slot, `text.step`, radius `GRIP_DOT` =
  1.2, columns `GRIP_DX` = 2.5 from the centre, lines `GRIP_DY` = 4.0 apart. The drag works as
  today. In Rodar no grip, no drag, and the tile starts `space::SM` from the row's left (as
  today when locked).
- **"⋯" on every row and section header, Montar only:** a ghost `IconButton` `Icon::Dots`,
  `Size::Sm`, its right edge `space::XXS` from the row's right, vertically centred. Tip "Item" /
  "Item" on items, "Seção" / "Section" on headers. The title ends `space::XS` left of it. On a
  header the gear sits `space::XXS` left of the "⋯".
- **Its menu** is the row's right-click menu (one menu, two ways in):
  - item: today's `entries(..)`, a separator, Subir, Descer, Remover (`Purpose::Delete`, red,
    last). Subir and Descer are disabled where `step_visible` gives `None`.
  - section header: Renomear (starts today's inline name edit), Subir, Descer, Remover.
  - In Rodar, right click opens today's entries without Subir, Descer, Remover; a header has
    no right-click menu.
- **Remove** `show_controls`, the floating strip, `RowParts::up/down/remove/controls` and
  their focus bookkeeping. Keep the keyboard (Delete, Alt+arrows) in Montar.
- The rows' rectangles do not depend on hover or selection. Within a mode nothing moves; the
  mode decides whether the grip and "⋯" slots are there.

## Done when

- Behaviour: headless tests that each menu entry pushes the same `Intent` as today's button
  (`MoveTo`, `Remove`, `RenameSection`), that Rodar shows no "⋯" and no grip, and that a locked
  run order refuses a drag.
- Fit: the "⋯" never overlaps the title at 252 wide.
- Look: `scripts/view-screenshots.sh run-order-built`; columns 1, 2 and 4 match the references for the grip and "⋯". List every difference
  below.
- `scripts/check.sh` passes.

## Notes from implementation
