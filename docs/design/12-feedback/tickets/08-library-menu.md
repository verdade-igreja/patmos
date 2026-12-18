# 08 Biblioteca menu: only the four tabs

Status: open
Design: owner, 2026-12-18: "on the library menu we don't need any more the items creating new
song, creating new model, creating new version. It should be inside the music's page itself."

## What

- `view/top_bar.rs` `LIBRARY_ENTRIES`: keep Músicas, Slides, Mídia, Anúncios; remove
  "Criar nova música", "Criar nova versão", "Modelos de letra".
- Make sure each still has a home in the Músicas pages:
  - **Nova música**: the Músicas tab already has its row (`lib-new-song-row`); keep it.
  - **Nova versão**: an Outline button on the song page (`view/song_page.rs`) header, next to the
    versions, opening the same flow as `Intent::NewVersion`.
  - **Modelos de letra**: an Outline button on the song page's look/model row (or the Músicas tab
    foot if the page has none) that opens the Aparência da letra page (`Intent::TextLook`).
- Remove the now-unused `Intent`s from top_bar only if nothing else uses them.

## Done when

- Tests: the Biblioteca menu has four entries; the song page buttons push NewVersion / TextLook.
- Fit: song page at 1280×680 and 960×510 in both languages.
- Look: `scripts/view-screenshots.sh song`; describe under Notes.
- `scripts/check.sh` passes.

## Notes from implementation
