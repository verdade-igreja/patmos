# 06 The checklist: Montar only, neutral bar

Status: done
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

- `parts(column, metrics, locked)`: locked, the footer has height 0 and the list reaches the
  bottom. `checklist::show` already returns on an empty footer.
- `colors` became `fill(theme, tone)`: `text.soft` for Empty, None and Some, `status.good` for
  All. The track is always `surface.control`, filled from the left by the done fraction. All
  done: the count turns green and a check comes before the label.
- The count reads "2/4" in both languages (`check-foot-count`).
- Tests: `parts` with and without the lock; the tones; the painted bar (no red or amber, soft
  fill, green when all is done); a locked run order shows no checklist. The old test that a
  locked run order still took checklist items is replaced: this ticket reverses that rule.
- Look check (both frames, both languages): the footers of columns 1 and 5 match, and columns
  2 and 3 have none. Difference: column 4, the free run order with no checklist, still shows the
  empty bar where the reference shows nothing. Whether a run order without a checklist hides
  the bar is the owner's call.

