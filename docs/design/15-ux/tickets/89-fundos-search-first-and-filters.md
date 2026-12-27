# 89 Fundos: search first, then filters, and a sort

Status: open
Priority: P1
Size: M
Blocked by: 88
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Asked for by the owner, 2026-12-27: "on fundos panel, let's change the 4 options (imagem, video, animado, gerado). The first field should be the search field with twice the current width. second will be a button to filter images only, another for videos only, another for gerado (we probably need a better name for it, but this is for the images and videos generated with our backdrop plugin); there is no need to have "animado". have a sort button option by color or by name. make novo fundo button to have a different color."

Today the four tabs split the backgrounds, so nobody sees them all in one place, and the search looks only in the open tab. "Gerados" lists only the images saved from the fundo generator; its videos are under "Vídeos" and its looks, played as they are drawn, under "Animados".

## What

- The header, from the left: the search, twice as wide as now; the filters "Imagens", "Vídeos" and "Gerados" (name below); the collection; the colour; the sort; "Novo fundo"; how many rows; expand.
- The filters are buttons that turn on and off. With none on, every background is listed, and the search looks in all of them. One is on at a time.
- "Animados" goes away as a tab. Its looks are made by the generator too, so they are listed with every background and under the filter of the generated ones. Nothing that can be used today is lost.
- A sort button: "Nome" or "Cor". By colour, the backgrounds go around the colour wheel, then white, grey and black; each goes by its strongest colour. It keeps the last choice.
- "Novo fundo" gets the blue of the one action.

## To settle in the draft

- The name in place of "Gerados". Recommended: **"Criados"** ("Made here" in English): the backgrounds made in Patmos. Others: "Feitos no Patmos", "Do Patmos".
- What the list shows with no filter when a saved choice of tab exists from before. Recommended: everything, by name.
- Narrow windows: what folds first. Recommended: the colour and the sort go into one "⋯", the search and the filters never.

## Notes for the build

- 35 changes the same header ("⋯" with the rows and "Novo fundo"). Settle both in one draft; what the owner said here wins.
- The colours of each picture are known already (the "Cor" filter reads them from the thumbnails), so sorting reads nothing from the disk.
- The chosen background, Shift and Ctrl choices, the arrow keys (82) and a drop of files work the same over the mixed list.

## Done when

- Tests: no filter lists every kind; each filter; the filters and the search together; both sorts, with and without accents, and a file with no colour yet goes last; looks are found with the generated ones; the choices are kept after a restart.
- The rectangles of the header do not depend on the filter, the sort or what is typed.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
