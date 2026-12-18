# 05 The live song in the right column, and its keys

Status: open
Blocked by: 01-shell/06-bars
Design: the right column of ../reference/song-page-<lang>-<h>.png, ../notes.md#the-live-song-in-the-right-column-every-state-not-only-with-a-page

## What

Draft: `live_list` in `design/song.rs`, and the page keys in `bottom_bar` of `design/bars.rs`.

- The Próximo slot (`monitors::show_next`, `next_slot_height`) goes away in every state. Under
  Programa: the live song's title and "n / total", then one text row per slide; the live one
  `warm_fill` + 2 px `emphasis`; a click goes live on that slide; it scrolls to keep the live
  row visible.
- Alt + ↓ / Alt + ↑ and Page Down / Page Up move the live song one slide, even while a text box
  has the focus (`keys.rs`, consumed before the text edit sees them).
- While a page covers the centre, the bottom bar shows "Alt ↑ Anterior" and "Alt ↓ Próximo
  slide" at its right end; a cap grows to fit its key text.

## Done when

- Tests: a row click and each key send the live-slide intent; the keys work with the lyrics box
  focused; row rectangles do not depend on which is live.
- Look: compare the right column with `song-page-*`.
- `scripts/check.sh` passes.

## Notes from implementation
