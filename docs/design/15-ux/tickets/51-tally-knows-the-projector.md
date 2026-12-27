# 51 "AO VIVO" only when the church can see it

Status: built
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

While an item is live and the church cannot see the output (F7 hidden, or the projector gone), the top bar says "Projeção desligada" / "Projection off" in the primary text colour with a warning icon, in place of "AO VIVO" / "LIVE". A click on that mark shows the projection again when F7 has it hidden. When the projector is gone and F7 is still on, the click opens Configurações > Telas and leaves F7 alone. If both are true, the click shows the projection first. The live slot keeps the width of the longer mark, so the title does not move. The run-order row and the song, video and announcement cards keep their amber outline and drop the amber fill and badge. The amber returns when the church can see again. "AO VIVO" / "LIVE" themselves are unchanged.

An announcement on air with no live run-order item had no title, so the tally did not appear. `live_title` now uses that announcement's name.

`monitors-today-no-projection` now dims Programa and draws the same caption the app uses, and it leaves the live tag off.

Checked by test: hidden, shown, screen lost, with a song, a video and only an announcement; the live slot, cards and rows do not move; the longer off label fits with a long title in both languages at 1280×680 and 960×510; a click on the off tally toggles projection when F7 hid it; a click opens Telas when the projector is gone and F7 is still on; when both are true the click shows the projection first.

Not checked: a real projector, Windows, macOS, a screenshot compare of the design harness.

`scripts/check.sh` passed.
