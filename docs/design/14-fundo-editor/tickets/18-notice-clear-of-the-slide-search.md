# 14/18 The notice bar stays clear of the slide search

Status: done (2026-12-24).

## Problem

Found clicking through the running app: with a song open, the notice bar (for example "Só há uma tela…")
covered the slide search until it was closed.

## What

Over a song the bar sits just above the search row. Elsewhere it stays at the bottom of the centre.

## Done when

- The layout test places the bar above the search.
- `scripts/check.sh` passes.
