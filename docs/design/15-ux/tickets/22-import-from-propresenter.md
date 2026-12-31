# 22 Bring songs from ProPresenter

Status: open
Priority: P2
Size: L
Blocked by: 21, 50
Design: none needed; words, behaviour or an existing widget

## Problem

The church's song library is in ProPresenter. To move to Patmos, every song must be retyped or pasted by hand.

## What

Decided by the owner, 2026-12-27: ProPresenter is the first importer. Other programs wait until someone needs them.

1. Before any code, the owner gives a few real song files and the ProPresenter version. The file format changed between versions, so confirm it from those files and write it here. Real lyrics do not go into the repo: the tests use made-up songs in the same format.
2. Import a folder or chosen files through "Importar pasta…" and its report (ticket 21).
3. Keep the title, sections, slide breaks, order and accents. Leave fonts, colours and media behind, and say so in the report.
4. A file that cannot be read is listed in plain words. The others still come in.

Reading runs off the window thread (docs/speed.md §1 and §6) and shows its progress (ticket 50).

## Done when

- Tests: accents, sections, a custom order, a song with no text, a broken file, a duplicate.
- Importing the same folder twice adds nothing.
- The owner's real files were imported and checked against ProPresenter.
- `scripts/check.sh` passes.

## Notes from implementation

Not built (2026-12-31): step 1 needs the owner's real song files and the ProPresenter version,
and they have not been given. The file format is not to be guessed.
