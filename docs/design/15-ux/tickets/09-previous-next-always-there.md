# 09 Big Anterior and Próximo, always in the same place

Status: open
Priority: P1
Size: M
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

principles.md calls Anterior, Próximo and Preto the most frequent commands and says they are the largest targets, at fixed places. Today the main screen has no Anterior or Próximo at all: they show only while a page is open, as 11 px text labelled Alt ↑ / Alt ↓. A new volunteer cannot tell that the arrows or Space move the slides. Preto is as small as the rarest key.

## What

- The bottom bar always shows Anterior and Próximo at its right end, larger than the F keys, with the caps ← and → (Alt ↑ and Alt ↓ while a page is open). Their rectangles never change.
- Preto gets the same larger size. The rest of the F keys stay as they are.
- Dimmed at the first and last slide. With a video live they are dimmed.

## Done when

- Rectangles are equal with nothing, a song, a deck and a video live, and with a page open.
- Fit at 1280x680 and 960x510 in both languages.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
