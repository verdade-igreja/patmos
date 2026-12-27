# 76 "Adicionar" also adds a section

Status: built
Priority: P2
Size: S
Blocked by: none
Design: direct

## Problem

Asked for by the owner, 2026-12-27: the "Adicionar" button should allow adding a section too.

"Adicionar" in the run order (`add_row`, `view/run_order.rs`) offers Música, Mídia and Slide. A section is only in the "⋯" menu of the roteiro, as "Nova seção" (`Intent::NewSection`), where nobody who is building the order looks for it.

## What

- "Adicionar" gets "Seção", last, after a divider, in every place the button is.
- From a section's "Adicionar", the new section goes right after that section and its items. From the one at the end, it goes to the end.
- It opens with its name ready to type, as "Nova seção" does today. Enter keeps the name; Esc cancels and adds nothing.
- The new section is where the next items go.
- "Nova seção" stays in the "⋯" menu.
- A locked roteiro offers none of it, as today. "Desfazer" takes the section out.

## Done when

- Tests: from a section in the middle, from the last one and from an empty roteiro; Esc; locked; undo.
- The menu keeps its rectangle and fits in both languages at every size.
- Look: `scripts/view-screenshots.sh` PNGs before and after, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Built as written. "Adicionar" ends with "Seção" under a line; the new section goes after the one it was asked from, with its name ready to type. Esc takes it away again.
