# 47 One place for fundo animado

Status: open
Priority: P3
Size: M
Blocked by: 08, 35
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The same animated backgrounds live in two places with different tools: Fundos ▸ Animados (search, colour, rows) and Configurações ▸ Fundo animado (colour families, favourites, a quick panel, "Desligar"). A background is not a setting, and each place lacks something the other has.

## What

Decided by the owner, 2026-12-27: the page leaves Configurações. Fundos expanded gets the favourites filter and the quick colours for the chosen one. "Desligar" is F4 and the tile's menu. The row leaves the settings list.

## Done when

- Everything the page did can be done from Fundos, listed here one by one.
- Fit of the expanded panel at 1280x680 and 960x510.
- `scripts/check.sh` passes.

## Notes from implementation
