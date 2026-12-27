# 51 "AO VIVO" only when the church can see it

Status: open
Priority: P1
Size: S
Blocked by: 05
Design: none needed; words, behaviour or an existing widget

## Problem

With the projection hidden (F7), Programa dims and says "Projeção desligada · F7" (`live_monitor_caption`, `app/right_column.rs`). The top bar, the run-order row and the slide card go on saying "AO VIVO" in amber, because the top bar uses the projection only for a tick in the Ver menu (`view/top_bar.rs:423`). Someone who looks at the brightest mark on the screen believes the lyrics are on the wall. It breaks the Tally principle.

## What

The F7 half needs nothing from ticket 05. The "screen is gone" half does.

- While an item is live and the projection is hidden or its screen is gone (ticket 05), the top bar says "Projeção desligada" in place of "AO VIVO", in neutral with a warning icon. A click on it shows the projection again.
- The row and the card keep their outline, without the amber fill.
- The amber comes back at once with the projection.
- Bring the design harness up to date: `monitors-today-no-projection` still draws a normal live picture, without the dimmed picture and the caption that the app shows.

## Done when

- Tests: hidden, shown, screen lost, with a song, a video and only an announcement. Nothing moves.
- Fit of the longer label with a long title, in both languages, at both sizes.
- `scripts/check.sh` passes.

## Notes from implementation
