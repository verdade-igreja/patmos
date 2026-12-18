# 07 No Tom (key) anywhere

Status: done
Design: owner, 2026-12-18: "we don't want Tom anywhere."

## What

- Remove the Tom field from the song editor (`view/song_editor.rs` `song-key`, `app/song_editor.rs`
  `fields.key`, `Intent::Key`) and from any other screen that shows or edits the key (grep
  `song-key`, `.key` on songs in views, song detail, library rows, remote, slides).
- Keep the stored column/field in `patmos-library` and the import paths (no data migration);
  saving a song keeps whatever key it had. Only the UI goes.
- Remove the i18n key from both catalogs if unused.

## Done when

- Tests: the editor has no Tom control; saving a song from the editor keeps its stored key.
- Look: song editor screenshots (`today-panels` song-editor states), both languages.
- `scripts/check.sh` passes.

## Notes from implementation

- The Tom field is gone from the song editor. Title and artist share the first row
  (55% / the rest). `Intent::Key`, `Control::Key` and the view's `key` are gone.
  `song-key` is gone from both catalogs.
- The stored key stays in `patmos-library` and on import. A save copies the key from
  the song the draft started from, or writes an empty key for a new song. The sheet
  cannot change it.
- Grep of the views, song detail, library rows, the phone remote and the slides found
  no other place that shows or edits the musical key. The old wireframe still draws
  "Tom" (`design/wire/screens.rs`); that screen is not the live editor.
- Screenshots (`today-panels` song-editor and song-editor-new, pt-BR and en, 1080):
  the first row is Título/Artista (Title/Artist) only. No Tom or Key caption. The
  library list and the song detail show the artist under the title, with no key.
  The save button on the edit sheet is the same width as before.
