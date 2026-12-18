# 07 No Tom (key) anywhere

Status: open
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
