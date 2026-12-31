# 24 Bring "Modelos de roteiro" up to the design

Status: built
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

## Built

- Built without a separate draft approval: the owner's answer was to decide and keep going. There is no reference PNG; screenshots are in `.scratch/ux-review/24/`.
- One page: templates on the left with "+ Novo modelo" under them; on the right the name with its "⋯" (Duplicar, Excluir), the times in a row, then Seções and Checklist side by side.
- Lines are dragged by their grip and removed with "×". Every change is stored at once; Ctrl+Z gives back the last one, a deleted template too (its old run orders do not get the link back).
- A change that cannot be stored (no name, a name already taken, a bad time) stays on screen with the reason in the foot; leaving the template drops it.
- "+ Novo modelo" makes "Novo modelo" at once. "Salvar como modelo" makes the template from the open run order, links it and opens this page on it.
- The sheet is gone.

