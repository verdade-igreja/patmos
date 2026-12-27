# 09 Big Anterior and Próximo, always in the same place

Status: built
Priority: P1
Size: M
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-service-*.png`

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

Anterior and Próximo are kit buttons at the right end of the bottom bar, on every screen of the main window (`show_steps` in `view/top_bar.rs`). They work for a song and a deck. The caps are ← and →, or Alt ↑ and Alt ↓ while a page is open. Preto has the same height and is lit amber while on. The bar grew from 32 to 44 points; the rows under Programa may now be as short as 36 points, so two rows of Fundos still fit at 1280×680.

Differences from the reference: the F keys sit where the kit's own caps put them, a few points to the right.

Look: `scripts/view-screenshots.sh ux-service-built`, beside `../reference/ux-service-*.png`.
