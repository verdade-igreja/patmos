# 01 A page in the centre column

Status: open
Blocked by: 01-shell/06-bars
Design: ../reference/song-page-pt-br-680.png, ../reference/song-new-en-1080.png, ../notes.md

## What

- `Centre.page` (in `view/shell.rs`) opens a page over the whole middle column: centre and the
  fundos strip, between the run order and the monitors, under the top bar and over the bottom
  bar. The run order and the monitors keep working.
- A page has a header (`HEADER_H` 48, line under it in `border.subtle`), a body and a foot
  (`FOOT_H` 52, line over it). "Voltar" and Esc close it ([Esc order](../../wireframes/flows.md)).
- The song detail, "Editar versão" and "Editar arranjo" stop opening as sheets; they become the
  song page (ticket 03). Settings, the library and Fundo animado stay sheets for now.

## Done when

- Tests: a page's rectangle is the middle column at 1280×680 and 1920×1080; the run order and
  monitors rectangles do not change when a page opens; Esc closes it.
- `scripts/check.sh` passes.

## Notes from implementation
