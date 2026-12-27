# 21 Import ordinary lyrics files

Status: built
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

`patmos_core::read_song` and `decode` (`lyrics_file.rs`). Files with Patmos's header are read as before. UTF-16 with its mark (Notepad's "Unicode") is read too.

**Changed from the ticket:** the first line becomes the title only when it is the file's name, or a short line on its own that no later line repeats. Otherwise the file's name is the title and every line stays in the lyrics. With the rule as written, a file that starts straight with the lyrics lost its first line.

A `.txt` dropped anywhere but the run order is imported as a song; a folder only with Músicas open, because elsewhere a folder is media. A file over 1 MB is refused as too large for lyrics. Files with nothing to open (empty, unreadable, too large) have no "Abrir em Nova música".
