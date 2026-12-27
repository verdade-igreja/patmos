# 71 Remove a section together with its items

Status: built
Priority: P2
Size: S
Blocked by: 04
Design: none needed; words, behaviour or an existing widget

## Problem

Asked for by the owner, 2026-12-27: "when deleting a section in the roteiro, have an additional button on bottom-left to delete all the items altogether".

"Remover" on a section header takes out only the header, at once (`RunIntent::Remove`, `app/run_column.rs`). Its items stay and fall under the section above. Clearing a whole section means removing every row by hand.

## What

- Removing a section that has items opens the kit's dialog, "Remover a seção <nome>?", which says how many items it has.
- Bottom left, red: "Remover também os itens". Bottom right: "Cancelar" and "Só a seção", which does what "Remover" does today.
- A section with no items goes at once, as today, with no dialog. Its items are the rows down to the next section header.
- When an item of the section is on air, the dialog says that removing the items takes it off the screen.
- Either way it is one step: one "Desfazer" (or Ctrl/Cmd+Z) brings back the section and its items, in their places. As in ticket 04, undo puts nothing back on air.
- A locked run order still refuses.
- The kit's dialog gets an optional third button at the bottom left. Without it, no dialog changes. Focus starts on "Cancelar"; Esc and a click outside mean "Cancelar"; Enter never removes the items.

This is a choice between two actions, not an "are you sure", so it does not go against docs/ui-guidelines.md §8.

## Done when

- Tests: only the section; the section and its items; one undo restores both in order; an empty section shows no dialog; the last section; an item on air; locked; Enter and Esc remove nothing.
- The dialog fits at 1280x680 and 960x510 in both languages, and the kit gallery shows it.
- `scripts/check.sh` passes.

## Notes from implementation

The dialog has a third button on the left, "Remover também os itens", in red; "Só a seção" is the main answer. One undo brings back the section and its items. With the item on air inside, the text says it leaves the screen. Locked, nothing is asked. The kit has it as `choose`.
