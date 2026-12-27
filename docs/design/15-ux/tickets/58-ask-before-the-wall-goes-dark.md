# 58 Two more ways to empty the wall by accident

Status: open
Priority: P1
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

"Fechar o roteiro" ends what is on air at once (`close_run_order` → `go_free` → `switch_event` → `end_live`, `app/run_column.rs`). Opening or creating a run order asks first; this entry does not. Deleting the song that is on air asks about the library and the run orders, but does not say that the wall goes dark too (`confirm_delete`, `app/modals.rs`).

## What

- "Fechar o roteiro" with something on air asks, with the same dialog as opening another one. Ticket 56 may remove both questions later.
- The question for deleting a song that is on air adds: "Ela está no ar. Excluir apaga a tela da igreja."

## Done when

- Tests: close the run order with a song, only an announcement and nothing on air; delete the live song and another one.
- Keeping the run order changes nothing on the output.
- `scripts/check.sh` passes.

## Notes from implementation
