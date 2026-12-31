# 47 One place for fundo animado

Status: built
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

## Built

No draft was approved first (the builder was told to decide). Configurações, the menu bar and "find anything" no longer offer "Fundo animado". What the page did, and where it is in Fundos:

1. Pick a look for behind the words: click its tile (the Animados tiles are among the files of "Fundos").
2. See what is live: the amber edge on the tile; Programa names it.
3. Turn it off: F4, or "Tirar fundo" on the tile's menu.
4. Filter by colour: "Cor" and the search field.
5. Favourites: "Favoritar" on the tile's menu; "Só favoritos" beside expanded Fundos (files are hidden while it is on; the docked strip shows everything).
6. A new one: "Novo fundo".
7. Quick colours of the chosen one, its preview, "Usar agora" and "Todos os ajustes…": the column beside expanded Fundos. Where there is no room for a column (1280x680, 960x510) it is a band under the grid, without the preview.
8. Edit, delete (asks first): the tile's menu.
9. Export a video: "Exportar vídeo…" on the tile's menu; the progress line is in the column, and the notice bar offers "Mostrar na pasta".

Left over: the page's own code (`Topic::Plugins`, the grid of `view/fundo.rs`) can no longer be reached from the app. About forty view tests of the fundo editor are written through that page, so removing it is a clean-up of its own.
