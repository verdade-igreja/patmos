# 04 Nova música: paste and check

Status: done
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

- The parse is `Song::from_new_paste` (`patmos-core/src/song.rs`). A stanza whose first line is
  a short `Label:` (at most 24 characters, 3 words) is named by it. A one-line stanza ending in
  `…` or `...` that starts an earlier stanza's first line is folded into a repeat of it. A
  stanza left unnamed is "Verso n" (`new-song-verse`). A stanza equal to an earlier one is
  already a repeat by `from_pasted`.
- The page is `Page::NewSong` (`app/new_song.rs`, `view/new_song.rs`). It reuses the song
  page's `caption` and `slide_grid` (which now takes the slides and an id) and the shared
  `slides_of` / `step_name` in `app/song_page.rs`.
- "SEÇÕES ENCONTRADAS" lists the arrangement's steps: "n linhas" for the first time a section
  is sung, "repete o <nome>" after.
- No Tom: the owner removed the key.
- "Adicionando em" lists the run order's sections (not Anúncios) and "Fim do roteiro". It
  opens on the section the library was adding to, else the live item's, else the end. "Salvar
  e adicionar" goes after the live item when the live item is in that section, else at the
  section's end (`add_index`), and the new row is selected. "Só salvar" selects the song in
  the library. Both close the page.
- Enter saves and adds when no text box has the key; in the lyrics box Enter is a new line,
  so Ctrl+Enter saves from there. Both are disabled until the song is valid (a title and a
  lyric).
- Esc in the lyrics box leaves the box first (as on the song page); the next Esc discards,
  asking "Descartar a música?" when something was typed. "Voltar" does the same.
- "Nova versão" from the menu still opens the old editor sheet; "Nova música" from the menu
  and the library open this page.
- Screenshots compared with `song-new-pt-br-1080` and `song-new-en-680`: same places. The
  design screen now renders the real view fed by the real parser.
