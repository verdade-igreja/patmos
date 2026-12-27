# 13 Slides first on a small laptop

Status: built
Priority: P1
Size: M
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-service-*.png`

## Problem

On the target laptop (1280x680 PNG `centre-today-song-quick`) the operator sees four whole slides and the tops of two more. The Fundos strip takes about 200 points even with nothing in it, the slide search about 50, and each card leaves half its height empty under two lines of text.

## What

- Cards are as tall as the song's longest slide needs, the same height for the whole song.
- "Buscar nos slides" becomes a button in the header that opens the field over the grid. Ctrl/Cmd+Shift+F opens it.
- Under 760 points of height the Fundos strip starts folded. The operator's own choice is kept after that.
- Target: a 12-slide song of two lines is fully visible at 1280x680 with the strip folded, and at least eight slides with it open.

## Done when

- Tests count the visible cards for that song in both cases.
- One- to six-line slides, both languages, no text cut.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Cards take the height of the song's longest slide, and grow from 220 to 280 points wide when its lines need it, up to four columns. The edit box needs more room than a short card, so it covers the cards under it and moves none. The search is a button in the header (Ctrl/Cmd+Shift+F, Esc closes it) and opens over the grid. Under 760 points of window height Fundos starts folded, until the operator folds or opens it once; a library that already holds a choice keeps it.

At 1280×680 with a 12-slide song of two lines: all twelve with the strip folded, nine whole with it open.

Differences from the reference: the folded strip is 48 points, as it already was, not 40; the real strip shows its own controls and smaller tiles.

Look: `scripts/view-screenshots.sh ux-service-built`, beside `../reference/ux-service-*.png`.
