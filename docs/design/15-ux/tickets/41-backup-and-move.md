# 41 Back up the library and move it to another computer

Status: built
Priority: P2
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

All songs, run orders and media live on one computer, and nothing in the app copies them out. Only a song at a time can be exported. If the booth computer dies, so does the library.

## What

- Configurações ▸ Sistema gets "Cópia de segurança": "Salvar cópia…" writes one file with the database and the media, and "Restaurar…" reads it. The page says when the last copy was made.
- Access keys (Emet, OBS) and paired phones stay out of the copy, and the page says so.
- Restoring first keeps the current library beside it, and says where. It is refused while something is live.
- The work runs off the window thread, with progress and Cancelar.

## Done when

- Tests: save and restore on an empty data folder gives the same songs, run orders and media; a cut file is refused and changes nothing; no key is in the file.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- Configurações ▸ Sistema ▸ "Cópia de segurança": "Salvar cópia…" and "Restaurar…", the date of the last copy, and what is left out.
- The copy is one `.zip` with `patmos.db` and `media/`. New dependency: `zip` (MIT).
- Left out: the Emet key, the OBS password and paired phones. They are removed from the copied database, also on restore of a file made elsewhere.
- Restore reads and checks the whole file first, then takes effect when Patmos next opens (the open library is never swapped under the app). The library from before moves to `before-restore-<date>` beside it, and a notice says where. It is refused while something is on air. A second Patmos already open keeps its library.
- Writing and reading run on their own thread, with the progress row and Cancelar of ticket 50.
- Not checked: a real run of the app, a restart after restore, Windows, a copy of several gigabytes.
