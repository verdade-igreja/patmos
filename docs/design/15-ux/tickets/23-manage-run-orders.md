# 23 Rename, delete and copy run orders in plain sight

Status: open
Priority: P2
Size: M
Blocked by: 04, 53
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

A run order cannot be renamed or deleted: the library has no function for either. A wrong one stays in the list forever. Copying last Sunday, the most common start, is hidden behind a right click that a line of small text explains.

## What

- Each row in Roteiros gets the "⋯" that run-order rows have: Abrir, Copiar, Renomear, Mudar dia e horário, Excluir.
- "Copiar o último" becomes a start card of its own, filled with the latest run order of the same weekday.
- Excluir happens at once with "Desfazer". The open run order cannot be deleted while something is live.
- The run order's title in the left column can be renamed with a double click.

## Done when

- Library and view tests for each action, and undo of a delete with all its items.
- The songs, media and decks of a deleted run order stay in the library.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
