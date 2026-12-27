# 08 The fundo editor throws work away silently

Status: built
Priority: P1
Size: S
Blocked by: 04
Design: none needed; words, behaviour or an existing widget

## Problem

Esc, "Fechar" and even a click beside the sheet drop every unsaved change (`sync_fundo_sheet`, `app/mod.rs:2307`). One stray click loses ten minutes of tuning.

## What

- A click beside the sheet does nothing when there are changes.
- Esc and "Fechar" close at once and the notice bar says "Alterações descartadas" with "Desfazer", which opens the editor again with the draft as it was.

## Done when

- Tests: each way out with and without changes, and the draft restored in full, including Camadas and Cores.
- `scripts/check.sh` passes.

## Notes from implementation

A click beside the fundo sheet does nothing when the draft has changes. Esc and "Fechar" still close at once. If there were changes, the notice says "Alterações descartadas" with "Desfazer", which opens the editor again with the draft, the typed name, the tab and the Camadas and Cores changes as they were. Without changes, every way out just closes. Opening the fundo editor again drops that discarded draft. A later run-order change hides the notice action; Ctrl+Z then undoes that later change, and the draft stays discarded until its own step is on top.

"Voltar" still returns to the grid and keeps the draft in the quick panel, as before.

Checked by test: Esc, "Fechar" and a click beside the sheet, each with and without changes; Desfazer restores the draft including Camadas and Cores; a move after a discarded draft is what Ctrl+Z undoes; opening the editor again drops the discarded draft.

Not checked: a real projector, Windows, Mac, or a volunteer clicking beside the sheet on a live Sunday.
