# 04 Nova música: paste and check

Status: open
Blocked by: 01, 02
Design: ../reference/song-new-<lang>-<h>.png, ../notes.md#nova-música-new

## What

Draft: `paste_page` in `design/song.rs`. Replaces "Nova música" in `song_editor`.

- Parse the paste (in `patmos-core`): the first line is the title; blank lines split sections;
  "Refrão:" / "Chorus:" labels name one; a stanza equal to an earlier one is a repeat of it.
- "2 CONFIRA" shows the title field, the sections found and the slides.
- "Adicionando em <seção>" menu; "Só salvar"; "Salvar e adicionar em <seção>" (Enter). Added
  after the live item when it is in that section, and selected. Nothing goes on the wall.
- Esc discards (asks only if something was typed).

## Done when

- Tests: the parse of the reference paste gives Verso 1, Refrão, Verso 1 (repeat); the add
  lands after the live item; Enter saves and adds.
- Look: compare with `song-new-*`.
- `scripts/check.sh` passes.

## Notes from implementation
