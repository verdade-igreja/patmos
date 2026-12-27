# 24 Bring "Modelos de roteiro" up to the design

Status: open
Priority: P2
Size: M
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The one screen that never got its redesign (PNGs `today-panels-run-types`, `run-template`): a grey box of centred text lines that do not look clickable, a yellow button across the page, then a sheet that covers Programa with nine red bins and a full-width green save. Yellow means live and red means danger everywhere else. The library can delete a template (`delete_run_template`), but no screen offers it.

## What

- One page like Aparência da letra: templates on the left, the chosen one on the right with Seções, Horários and Checklist. Rows are dragged to reorder, and removed from a quiet "×" with undo.
- It saves by itself, with Ctrl+Z and "Pronto". Duplicar and Excluir are in the "⋯".
- The sheet and its colours go.

## Done when

- Tests: edit, reorder, undo, delete. A bad time shows its error in the reserved line and is not saved.
- Fit at 1280x680 and 960x510 with 8 sections and 8 checklist lines.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
