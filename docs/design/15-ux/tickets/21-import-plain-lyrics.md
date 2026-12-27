# 21 Import ordinary lyrics files

Status: open
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

"Importar pasta…" reads only `.txt` files in Patmos's own format. A plain file of lyrics fails with "missing separator" (`parse`, `patmos-core/src/song_file.rs`), and one saved by an old Windows program fails because it is not UTF-8 (`import_songs`, `patmos-library/src/lib.rs:2670`). The report shows the parser's English text. A church moving from another program starts with an empty library.

## What

- A file without Patmos's header is read like a paste in "Nova música" (`Song::from_new_paste`). The title is the file name when the first line is long or repeats later.
- Files that are not UTF-8 are read as Windows-1252.
- `.txt` files or a folder dropped on the Músicas tab import too.
- The report first says what matters ("48 músicas novas, 2 com problema"), then lists the problems in plain words, each with "Abrir em Nova música".

## Done when

- Tests: Patmos's format, plain lyrics, Windows-1252 with accents, an empty file, a duplicate.
- Importing the same folder twice adds nothing.
- `scripts/check.sh` passes.

## Notes from implementation
