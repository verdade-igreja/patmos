# 13/12 Name what is on air

Status: done (2026-12-24).

## Problem

Found clicking through the running app. With a fundo animado on air by itself the top bar said
"AO VIVO look:rays", an internal key, and the Programa monitor's caption still named the picture it had
replaced ("Fundo: Verde"). After Sortear changed the movement, the suggested name kept the old one
("Raios de luz · azul" for Bokeh).

## What

- The top bar and the caption use the name the operator sees on the tile.
- While a fundo animado shows, behind a song or alone, the caption names it, not the file under it.
- The suggested name of a changed look starts with the movement it has now.

## Done when

- A test puts a file and then a look on air and reads both names.
- A test changes the movement of a selected look and reads the suggested name.
- `scripts/check.sh` passes.
