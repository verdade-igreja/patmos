# 41 Back up the library and move it to another computer

Status: open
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
