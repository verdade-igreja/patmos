# 03 Event header

Status: done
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

Built by Claude (Grok's runs stopped on "High Load"; its small edits were kept: the `run-event`
label, `MenuEntry::enabled`, and the draft header removed from `shell_design.rs`).

- `toolbar` in `run_order.rs` is the header. `header_parts` gives the title and "⋯" rectangles,
  `event_entries` the menu for a state; both are pure and tested. The menu is a kit `Menu` anchored
  under "⋯", right edges aligned; a pick closes it, and a disabled view (a confirm open) closes it.
- Close is the last entry, after a separator, its label in the danger red. The kit gained
  `MenuItem::danger` / `MenuEntry::danger` (with a gallery cell), and the app maps
  `Purpose::Close` / `Purpose::Delete` onto it through `PurposeExt for MenuEntry`, so the
  red-only-for-close-or-delete rule stays in `purpose.rs`.
- `State::meta` is kept but not drawn (`#[allow(dead_code)]`): where the date and count go is
  open for part 02. Removing it would touch the loader, the design screens and the strings.
- Look, all four PNGs: identical except row y = 94 along the header's bottom. The references show
  a 2 px line there because the draft painted its 1 px line over the old toolbar's own rule; the
  built header has the single 1 px `border.subtle` line the ticket asks for.
- The open menu is not in the references; its look is the kit menu's (Close in red).

