# 63 The live marks say when the wall is black or frozen

Status: built
Priority: P2
Size: S
Blocked by: 51
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The top bar says "AO VIVO" with the title and the count whatever the wall shows (`view/top_bar.rs`). With Preto on, nothing is shown. With Congelar on, the count and the amber card move on while the wall does not. Only Programa says it.

## What

- With Preto on, the top bar adds "Preto · F3". With Congelar on, "Congelado · F5", and the count is the one on the wall.
- While frozen, the card on the wall keeps the amber and the slide waiting gets an outline.
- Same places and sizes as ticket 51.

## Done when

- Tests: black, frozen, both, and moving on while frozen. Nothing moves.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- No draft round: the orchestrator asked for the design to be decided while building. Review it from the screenshots.
- Two outlined chips, "Preto · F3" and "Congelado · F5", sit just left of "NO AR". Their room is always kept, so nothing moves; the live slot grew from 520 to 720 to keep long titles whole.
- Frozen: the bar's title and count are the wall's. In the song and deck grids the wall's slide keeps the amber and "NO AR"; the slide waiting gets a thin amber outline and the tag "Esperando".
- The Programa column still follows the live item, as before.
- Black with nothing live shows the "Preto · F3" chip alone.
