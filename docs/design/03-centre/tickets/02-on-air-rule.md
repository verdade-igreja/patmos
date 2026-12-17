# 02 Going on air: one rule, and Enter

Status: done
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

- `on_air` lives in `crates/patmos/src/app/view/on_air.rs`. Off: Click → Select, DoubleClick → GoLive, Enter → GoLive unless that card is live. On: Click, DoubleClick and Enter → GoLive, each once. Enter with nothing selected is not a card gesture: the caller selects the card after the live one, or the first. Tickets 03–05 call it from the cards; this ticket does not wire the cards.
- Enter is `KeyAction::Centre` on both key maps. A deck, an image and an announcement use the song map, as they do today. Space, the arrows, PageUp/PageDown and 1–9 are unchanged. Only an unmodified Enter with nothing focused, and with no modal, confirm, prompt or popup, becomes the centre action and is removed from the events. A focused widget (a text field or a button), a dialog or a menu keeps Enter. Shift+Enter and Alt+Enter are left alone. The operator and output matches accept the action and do nothing with it until the cards do.
- "⋯" is enabled only when `FrameIn.open_item` is the selected run-order row (and that kind is what the centre has open). The app sets `open_item` from `Selection::Item`. A library song, or a selected row that is not the open item, leaves "⋯" dimmed in place. The centre-built fixture's open item is that selected row, so the header in the reference states is unchanged.

