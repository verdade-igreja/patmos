# 10 Show which slide comes next

Status: built
Priority: P2
Size: S
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-service-*.png`

## Problem

"Standby": the operator should always know what the next press does. The Próximo picture is gone and nothing took over its job. The live card is amber and the next one looks like all the others, which matters most when a chorus repeats or after a jump to a section (the next slide is then not the neighbour).

## What

- The slide that Próximo would show carries a small "Próximo" tag with the → cap, in the centre grid and in the rows under Programa. Neutral grey: amber stays for live, blue for selected.
- On the last slide, the last row says "Fim da música".

## Done when

- Tests: plain order, a jump to a section, the return from it, the last slide, the last image of a deck that loops (Próximo stops there, only Auto goes round, so no tag).
- No card changes size.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

`Playback::next_position` says where Próximo goes, and `Next` itself uses it, so the tag cannot disagree with the key. It marks the card in the grid and the row under Programa. While a section off its turn still has slides of its own to show, no card is marked: those slides have no card. When the slide on air changes, the rows scroll so that both the live and the next row are seen, when both fit; on the last slide "Fim da música" is seen too.

Differences from the reference: none besides the scroll position of the rows, caught halfway in the pictures.

Look: `scripts/view-screenshots.sh ux-service-built`, beside `../reference/ux-service-*.png`.
