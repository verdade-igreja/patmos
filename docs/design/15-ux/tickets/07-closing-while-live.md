# 07 Ask before closing Patmos with something on air

Status: built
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

Closing the operator window while a song, an announcement or a background is on air now asks with the kit confirm: "Há algo no ar. Fechar o Patmos apaga a tela da igreja." Focus is on "Continuar no Patmos"; the other button is "Fechar o Patmos". Nothing on air still closes at once. The caption still sends Close; the next frame's close request is held. The updater sets `close_allowed` before it closes, so it does not ask twice.

Checked by test: song, announcement, background and nothing on air, through the close request the button and the system both produce; the caption sends Close; the updater close does not ask. `scripts/check.sh`.

Not checked: a real projector, Windows, Mac, a click on the dialog buttons in a live window.
