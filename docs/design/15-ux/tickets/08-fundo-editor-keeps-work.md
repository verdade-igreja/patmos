# 08 The fundo editor throws work away silently

Status: open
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
