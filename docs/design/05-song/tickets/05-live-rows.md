# 05 The live song in the right column, and its keys

Status: done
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

- `view/live_rows.rs` draws the rows; the shell's `live_rows` region runs from Programa's bottom
  to the column's bottom (it replaces `next_monitor`). The list remembers the last live row and
  scrolls only when it changes, so the operator can still scroll it by hand.
- A deck shows one row per image ("Imagem n", clickable); a video one row with its name (not
  clickable). Nothing live: the area is empty.
- Keys: `keys::take_slide_keys` runs before the frame draws and is skipped under a modal, a menu
  or a floating panel. Page Down / Up with no text focused still go through `take_commands`.
- Page keys: `top_bar::show_page_keys`, `Intent::PreviousSlide` / `NextSlide`; dimmed when the
  live item is not a song or cannot move. Seen in a test at 1280 and 1920; the built page
  (ticket 03) will show them in a screenshot.
- Removed: `show_next`, `next_slot_height`, `next_monitor_caption`, `paint_next_picture` and
  the `monitor-next-end` / `-nothing-after` strings. `monitor-next` stays for the old design
  drafts.

