# 13 Slides first on a small laptop

Status: open
Priority: P1
Size: M
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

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
