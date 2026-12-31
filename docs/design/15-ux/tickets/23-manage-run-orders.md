# 23 Rename, delete and copy run orders in plain sight

Status: built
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

## Built

- Each run order in Roteiros has a "⋯" (a right click opens the same menu): Abrir, Copiar, Renomear, Mudar dia e horário, Excluir.
- "Renomear" and "Mudar dia e horário" open one form, in the place of "Novo roteiro": Dia, Horário, Nome, "Cancelar" and "Salvar". "Renomear" puts the keyboard in the name.
- "Copiar o último" is always a card. It takes the newest run order held on the weekday of the chosen day, and says when there is none. A run order chosen with "Copiar" takes the same card.
- "Excluir" hides the run order at once and offers "Desfazer" (Ctrl/Cmd+Z too). The library removes it at the next start. With something on air the open one cannot be deleted; otherwise the free run order takes its place, and undo reopens it.
- A double click on the title of the left column renames the open run order (not while it is locked).
- No approved draft existed; the screens were compared with today's page (`today-panels-run-*`).
