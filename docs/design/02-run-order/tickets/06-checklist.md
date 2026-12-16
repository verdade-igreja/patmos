# 06 The checklist: Montar only, neutral bar

Status: open
Blocked by: 05
Design: ../reference/run-order-states-pt-br-1080.png (footer of columns 1 and 5; none in 2 and 3), ../notes.md#checklist

## What

- **Montar only:** `parts` takes the lock. Locked, the footer is empty (height 0) and the list
  runs to the column's bottom. `crates/patmos/src/app/view/run_order.rs`, `parts` and `show`;
  update the module doc of `run_order/checklist.rs` ("Nothing here looks at the lock" no
  longer holds).
- **The bar** (`run_order/checklist.rs`): fill `surface.bg`, 1 px `border.subtle` on top. The
  label "Checklist" `TextRole::Small`, `text.primary`, `space::MD` from the left. Right-aligned,
  `space::MD` in: the count "2/4" in a `CHECK_COUNT_W` = 56 slot, `text.muted`; left of it,
  `space::SM` apart, a `CHECK_TRACK_W` = 72 × `CHECK_TRACK_H` = 4 track, `surface.control`,
  full radius, filled `text.soft` to the done fraction.
- **All done:** the fill and the count `status.good`, and `Icon::Check` in `status.good` before
  the label, `space::XS` apart.
- `Tone::None` and `Tone::Some` paint the same (neutral); remove the red and amber. The popup
  is unchanged.
- The draft is `checklist` in `run_order_design.rs`.

## Done when

- Behaviour: `parts` tests: footer present unlocked, absent locked; the list grows by the
  footer's height. The tone tests updated.
- Look: `scripts/view-screenshots.sh run-order-built`; the footers of columns 1 and 5 match, and columns 2 and 3 have none. List every
  difference below.
- `scripts/check.sh` passes.

## Notes from implementation
