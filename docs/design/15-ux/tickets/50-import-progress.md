# 50 Show how far an import is, and let it stop

Status: built
Priority: P2
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

An import says "Importando…" and nothing else until it ends (`start_import`, `app/imports.rs`). With a folder of large videos that is minutes with no sign of life, no count and no way to stop. Any other notice replaces the text.

## What

- "Importando 3 de 12: vinheta.mp4" with a progress line and "Cancelar", in a place of its own that other notices do not replace.
- Cancelar keeps what is already in, finishes no half file, and says how many came in.
- New tiles appear as each file finishes.

## Done when

- Tests: progress, cancel in the middle (no partial file left), a failed file among good ones.
- The output's frame rate does not drop during an import with a video live (docs/speed.md §6). The measure is written here.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- A progress bar on its own row just above the notice bar: "Importando 3 de 12: vinheta.mp4", a thin line, "Cancelar". New kit widget `progress`.
- Cancel finishes the file in progress (so nothing is half copied) and then stops; it also drops imports still waiting. The notice says "Importação parada: entraram 3 de 12." Files already in go where the import was headed (run order, deck, collection).
- Song folders report progress and can be cancelled too; the report counts what was read.
- Not measured: the output's frame rate during an import with a video live. This was built without opening a window. The import stays on its own thread; the window thread only reloads the media list, at most once a turn, when files arrive. Check it on the booth computer with a large folder.
