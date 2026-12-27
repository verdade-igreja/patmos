# 20 Give a song its own background

Status: open
Priority: P1
Size: M
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Task 4 in principles.md is "change a song's background". The library stores a background per item and the output honours it, but no screen sets one: the app's only call to `set_item_background` clears it (`run_column.rs:539`). A click in Fundos sets one override for everything, which also wins over an item's own background. Operators must swap backgrounds by hand at each song.

## What

- The Fundos tile menu gets "Usar só em <música aberta>". The run-order row and the centre "⋯" get "Fundo desta música…", which marks Fundos as choosing for that song until a tile is clicked or Esc.
- It also accepts a fundo animado. If the storage takes only media, say so here and split that part into its own ticket.
- The header of Fundos always says where the choice goes: "Fundo de todo o roteiro" or "Fundo de Manhã no monte".
- A background chosen for the whole run order stays, as today, until it is changed. An item with its own background shows its own, and the next item without one goes back to the run order's. A church that never sets a song's background sees no change.

## Done when

- Tests: two songs with their own backgrounds go on air in turn and each shows its own; a song without one, after a song with one, shows the run order's; "Usar fundo do roteiro" clears it.
- Setting the background of a song that is not live changes nothing on the wall.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
