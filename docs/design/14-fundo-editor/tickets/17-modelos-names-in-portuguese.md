# 17 Modelos names in Portuguese

Status: done (2026-12-24).
Blocked by: 09

## Problem

Found in the running app. In the Portuguese interface Modelos shows names like "Malha · Envio · Navy Mesh"
and "Aurora · Deep Blue Aurora": the movement, then the English preset name, whenever the preset's four
colours are not a colour scheme.

## What

A look without a scheme shows its own name, without the movement, in the interface language. The Portuguese
names live with the preset data (`pt` in `patmos-backdrop/src/presets.rs`). "Envio" stays as a word. Looks
with a scheme keep "movement · scheme". Search finds a look by its Portuguese name, English name or movement.

## Done when

- Tests: names are unique in each language, every look without a scheme has a Portuguese name, both fit a
  tile (34 characters), and search finds a look by all three.
- `scripts/check.sh` passes.
