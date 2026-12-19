# 10 The Ao vivo badge moves to the top right

Status: done
Blocked by: 09 (same file; build after 09 is merged)
Design: owner, 2026-12-18: "the Ao vivo badge floating at the top left next to the logo should be
moved to the top right."

## What

- `view/top_bar.rs`: "AO VIVO" pill + the live title + "2 / 3" are right-aligned in the top bar,
  ending `space::LG` from the right edge (above the Programa column). The title ellipsizes from
  the room between the menus and the badge; the pill and the count never move (fixed widths,
  still rule). The menus stay on the left.
- Auto mode's bar and anything else the live group carries move with it.

## Done when

- Tests: the live group's right edge is the bar's right minus `space::LG` at 1280 and 1920; a
  long title ellipsizes and does not overlap the menus; rects do not depend on live / not live.
- Look: `main` and `bars` screenshots; describe.
- `scripts/check.sh` passes.

## Notes from implementation

## Notes from implementation

- Built by Claude (Grok's weekly limit was reached), on top of 09's logo.
- `view/top_bar.rs`: the live group lives in a fixed slot (`LIVE_W`, 520 pt, or less in a
  narrow window) ending at the bar's right padding. Inside it the count is flush right, the title
  sits just before it, and "AO VIVO" just before the title, so the group reads as one line. A long
  title ellipsizes inside the slot; the slot never grows into the menus.
- `on_air_parts` returns the pill, title and count separately; `TopOut.live` gives the slot.
- Test: at 1280×680 and 1920×1080, both languages, the slot ends at the right padding, keeps its
  width for a short or long title, the long title ellipsizes, and idle leaves the bar unchanged.
- Look (`bars`): logo + Patmos + menus at the left, "AO VIVO Grande é o Senhor 2 / 3" at the right.
