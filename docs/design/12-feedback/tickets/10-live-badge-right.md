# 10 The Ao vivo badge moves to the top right

Status: open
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
