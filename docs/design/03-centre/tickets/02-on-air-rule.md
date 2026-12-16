# 02 Going on air: one rule, and Enter

Status: open
Blocked by: 01
Design: ../notes.md#going-on-air

## What

- A pure function, in a new `crates/patmos/src/app/view/on_air.rs` (or next to the centre),
  that turns a card gesture into what happens:
  `fn on_air(gesture: Gesture, one_click: bool, live: bool) -> Option<Act>` with
  `Gesture::{Click, DoubleClick, Enter}` and `Act::{Select, GoLive}`.
  - Off: Click → Select; DoubleClick → GoLive; Enter → GoLive if the selected card is not live.
  - On: Click → GoLive; DoubleClick → GoLive (once, not twice); Enter → GoLive.
  - Enter with nothing selected: Select the card after the live one, or the first.
- **Enter** is a new key: add it to `keys.rs` for every live kind (song, deck, video, image,
  announcement) as a centre action, ignored while a text field has focus (search, edit box,
  rename). Space, arrows, PageUp/PageDown, 1–9 keep today's meaning.
- Tickets 03–05 call this function from their cards; this ticket only adds it and the key.

## Done when

- Behaviour: a table test of `on_air` for every gesture × switch × live; a key test that Enter
  maps to the centre action and is ignored with a text field focused.
- `scripts/check.sh` passes.

## Notes from implementation

