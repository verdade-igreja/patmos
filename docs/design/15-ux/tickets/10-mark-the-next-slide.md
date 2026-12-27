# 10 Show which slide comes next

Status: open
Priority: P2
Size: S
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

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
