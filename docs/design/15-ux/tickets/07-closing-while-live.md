# 07 Ask before closing Patmos with something on air

Status: open
Priority: P1
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

Closing the operator window while something is live takes the wall down at once. Only the output window refuses the close (`output_frame.rs:332`). The close button sits beside maximise in our own title bar.

## What

- With an item, an announcement or a background on air, closing asks: "Há algo no ar. Fechar o Patmos apaga a tela da igreja." Focus on "Continuar no Patmos". The other button is "Fechar o Patmos".
- With nothing on air it closes at once. The updater keeps its own question and does not ask twice.

## Done when

- Tests: close with a song, only an announcement, only a background, and nothing; by the button and by the system's close request.
- `scripts/check.sh` passes.

## Notes from implementation
