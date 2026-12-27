# 44 Tips that explain a key, and why it is dimmed

Status: open
Priority: P2
Size: S
Blocked by: 14
Design: none needed; words, behaviour or an existing widget

## Problem

"Congelar" and "Esconder texto" have no explanation: the bottom bar has no tips at all. A dimmed control never says why, so the volunteer clicks again. With the run order locked, "Adicionar" in Biblioteca is just grey.

## What

- Every key in the bottom bar gets a tip of one line: "Congelar: a igreja continua vendo este slide enquanto você mexe."
- Dimmed controls on the main screen, the run order and Biblioteca show the reason: "O roteiro está travado", "Nada no ar", "Escolha uma música".
- The kit's button takes the reason with `enabled(false)`, so new ones are asked for it.

## Done when

- Tests: the tip shows on a dimmed button, by pointer and by keyboard focus. Nothing moves.
- `scripts/check.sh` passes.

## Notes from implementation
