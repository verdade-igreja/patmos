# 89 Fundos: search first, then filters, and a sort

Status: built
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

## Draft, 2026-12-27

Screen `ux-fundos` in the design harness. Approved by the owner on 2026-12-27, with the name "Criados".

- Left to right: name, search, "Imagens", "Vídeos", "Criados", collection, colour, sort, where a click goes; on the right "Novo fundo" in blue, rows, expand.
- In a narrow strip the colour and the rows go into "⋯". The sort has room and stays, against the recommendation above. The search is twice its narrow width.
- From 35: a tile shows its "⋯" under the pointer, and no scroll bar shows when everything fits.

## Done when

- Tests: no filter lists every kind; each filter; the filters and the search together; both sorts, with and without accents, and a file with no colour yet goes last; looks are found with the generated ones; the choices are kept after a restart.
- No two controls of the header overlap at any strip width, tested in steps from 700 to 1700. Today they do from 1040 to about 1200: on a 1366×768 laptop the search covers the collection button (seen 2026-12-27).
- The rectangles of the header do not depend on the filter, the sort or what is typed.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Built 2026-12-27, with 35.

- `view/backgrounds/header.rs`: `plan` places every control from the strip's width alone; a test walks 700 to 1700. From 1300 the header holds everything; from 1028 the colour and the rows are in "⋯"; below, the sort too, and the search gives way down to about 100.
- The grid mixes files and fundos animados in one order (`Place`). The fundos animados are in no playlist, so they show with the first one, "Fundos". A look saved from the strip opens that list, so it is seen.
- "Criados" lists the shipped stills, the fundos animados, and the videos exported from them once imported. Patmos keeps the digest of each exported video (`made_videos`) from this version on; one exported before shows only under "Vídeos". "Vídeos" lists every video.
- The strongest colour decides the place in "Por cor": red, orange, yellow, green, blue, purple, white, grey, black, then what has no colour yet. Inside a colour, by name.
- The old saved tab is not read: the first start lists everything by name. Filter and sort are kept (`ui_bg_filter`, `ui_bg_sort`).
- When the open song has its own background, a fundo animado still goes to the whole run order: the header says so while the pointer is on one.
- Expanded, the first line has where a click goes and "Novo fundo"; the second has the search, the filters, the collection, the colour and the sort.
- Measured in release with 2,000 files: about 2 ms a frame before the last saving in it.

Differences from the picture (`reference/ux-fundos-*`), compared at 1080 and 680 with `ux-fundos-built`, in both languages; 510 was looked at on its own:

- The small controls are the kit's 24 high, and the caret of a list is on the left, as in the rest of the strip.
- The name keeps the room "Backgrounds" needs, so the search starts a little more to the right.
- The field that says where a click goes takes the room there is, and has the way back to the run order's background inside it.
- In English the search says "Search backgrounds": the longer hint was cut at 960×510.
- With a filter on, the search says "Buscar" and not "em todos os fundos".
- "Só de uma cor" and "Linhas" open beside the "⋯" menu, with what is chosen.
