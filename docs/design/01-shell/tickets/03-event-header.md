# 03 Event header

Status: open
Blocked by: 01
Design: ../reference/shell-live-pt-br-1080.png, ../notes.md#event-header

## What

The run order's toolbar becomes a one-row event header, in `run_order::parts(..).toolbar`
(`crates/patmos/src/app/view/run_order.rs`, `toolbar`).

- Fill `surface.bg`, a 1 px `border.subtle` line at the bottom.
- The event name: strong `TextRole::Title`, `text.primary`, `space::LG` from the left, truncated.
- At the right, `space::LG` in: a ghost `IconButton` with `Icon::Dots`, `CONTROL` square, tip
  "Evento" / "Event". It opens a kit menu with today's five actions, same intents and enable
  rules: lock or unlock, new section (not when locked), save as template, overwrite template,
  close the event (when `can_close`, `Purpose::Close`, last).
- The date and item count (today's second line) are not shown. See the notes: **open**, part 02.
- The draft: `event_header` in `shell_design.rs`, which paints over today's toolbar. The real
  view replaces `toolbar` instead of painting over it.

## Done when

- Behaviour: the menu's entries per state (locked or not, `can_close` or not) are tested, and
  each entry pushes the same `Intent` as today's button.
- Fit: a long event name truncates and does not overlap the "⋯" button at 1280×680.
- Look: the header in the four reference PNGs matches. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation
