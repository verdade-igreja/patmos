# 01 Row colours and marks

Status: done
Blocked by: none
Design: ../reference/run-order-states-pt-br-1080.png (columns 2 and 3), ../notes.md#colour, ../notes.md#rows

## What

How a row and a section header look at rest, in both modes. Paint only: no rectangle moves.
All in `crates/patmos/src/app/view/run_order.rs`, `ListPainter::row` and its helpers. The draft
is `item` and `section` in `crates/patmos/src/app/view/run_order_design.rs`.

- **Live:** fill `surface.card`, a `LIVE_STROKE` = 2.0 px `theme.emphasis` outline (inside).
  The tile is filled `theme.emphasis` and its icon is `surface.bg`. Remove the "AO VIVO" tag
  (`song-live-tag` in this view, `RUN_TAG_H`); the title takes its room.
- **Selected:** unchanged (1 px `accent.base` on `surface.card`). Live wins when both.
- **Tiles:** every kind is `surface.control` with a `text.soft` icon. `kind_well` goes.
- **An announcement on air** (`row.air.is_some()`) paints as live. Its button stays until
  ticket 05.
- **Section count:** remove `section_count`, `SECTION_COUNT_W` and its text.
- **Autoplay at rest:** the gear is drawn on every ordinary section header in both modes, not
  only on hover or focus: a ghost `IconButton`, `Size::Sm`, `.warm(running)`. Left of it,
  `space::XS` apart, a slot as wide as the word "AUTO" (i18n key `run-auto-mark`,
  "AUTO" in both languages), small semibold, `theme.emphasis`, drawn only while it runs.
- **Folded and holding the live item:** a circle of radius `LIVE_DOT` = 3.0, `theme.emphasis`,
  left of the "AUTO" slot, `space::XS` apart, drawn only when the section is folded and an item
  under it is live (or an announcement under it is on air). Its slot is always kept.
- Name new consts at the top of the module (`LIVE_STROKE`, `LIVE_DOT`); no bare numbers in
  `px(..)`.
- **The look check's screen, first:** rename the design screen `run-order-today`
  (`crates/patmos/src/app/design/run_order_today.rs`) to `run-order-built` and make it draw the
  real `run_order::show` with the same five columns as the `run-order` screen: same rows, lock,
  live, selection, folds, autoplay, checklist and the open event menu in column 5. Share the
  fixture from `design/run_order.rs` rather than copy it. Its PNGs then compare one-to-one with
  the references, for this ticket and the next five.

## Done when

- Behaviour: a pure helper says whether a folded section holds the live item; tested with the
  live item under it, under another section, and with no live item.
- Fit: the long-title column (3) at 252 wide ellipsizes titles and never overlaps the dot, the
  "AUTO" slot or the gear.
- Look: `scripts/view-screenshots.sh run-order-built` renders the real view with the part 02
  fixture. Compare columns 2 and 3 with the references for these points only (live, tiles, gear,
  "AUTO", dot, no count). The grip, "⋯" and add rows come in later tickets. List every
  difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- `run-order-built` (`design/run_order_built.rs`) draws `run_order::show` with the fixture,
  captions and column layout of `design/run_order.rs` (`each_column`, `columns`, `CHECKS`,
  `DATE`). It folds sections with `run_order_fold` and opens column 5's event menu with
  `run_order_event_menu`, both behind the `design` feature. The column's `Ui` now has an
  explicit scope (`column_scope`), so the fold key is reachable from outside; folds saved by
  an older build open once.
- `holds_live(rows, index)` is the pure helper; an announcement on air counts as live.
- Look check, columns 2 and 3 against the references (1080 and 680, both languages): live
  outline and amber tile, grey tiles, no tag, no count, gear at rest, "AUTO", folded-live dot all
  match. Differences, all expected from later tickets:
  - "AUTO" and the dot sit one control further left: the hover plus keeps its slot between
    them and the gear until ticket 04 removes it. Section names ellipsize that much sooner.
  - The on-air announcement keeps its green "No ar" button (ticket 05); the others keep
    "Publicar".
  - No lock button in the header, old menu without the date and count (ticket 02).
  - Columns 1, 4, 5: no grip, "⋯" or add rows (tickets 03, 04); checklist colours and its
    showing in Rodar (ticket 06).

