# 10 Work on a fundo animado

Status: open
Blocked by: 04
Design: ../reference/library-new-edit-fundo-pt-br-1080.png, ../reference/library-new-edit-fundo-pt-br-680.png, ../notes.md

## What

Takes the place of the fundo editor's sheet (`view/fundo.rs`, [part 14](../../14-fundo-editor/notes.md)).

- The preview plays on the left. Under it, "Começar de um modelo": the shipped looks in tiles, with "Ver os 136".
- The pane: Nome; Movimento (six pictures, the last "Todos…"); Cores (six); how long one loop takes; Sortear; Ajustes…. The pictures of Movimento are in the colours chosen, and those of Cores in the movement chosen: 12 stills, made on the worker, one at a time.
- In a small window the loop time is in "Ajustes…".
- "Ajustes…" has everything else the sheet has today (layers, glow, vignette, hue, BPM, locks), in the pane, scrolling. List every control here and where it went.
- The words follow [15-ux/36](../../15-ux/tickets/36-fundo-editor-words.md). Work is never lost, as 15-ux/08 has it.
- Editing the one on air does not change the wall until "Usar como fundo".

## Done when

- Tests: every control of the sheet has a place; a model replaces movement and colours and can be undone; Sortear respects the locks; the one on air stays as it was.
- Dragging the loop time stays at the screen's rate, with a video on air.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
