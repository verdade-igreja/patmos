# 50 Show how far an import is, and let it stop

Status: open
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
