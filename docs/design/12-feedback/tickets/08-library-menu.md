# 08 Biblioteca menu: only the four tabs

Status: done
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

- Built by Claude (Grok's weekly limit was reached).
- `LIBRARY_ENTRIES` holds the four tabs only; the folded menu and the macOS menu follow it.
- Homes: **Nova música** is the Músicas row as before. **Nova versão** was already on the song
  page (the "+" beside the version pills, `song_page.rs` `Control::AddVersion`) and in the
  preview's menu ("preview-new-version"), so no second button was added. **Modelos de letra** is a
  new dashed row "Modelos de letra…" / "Lyric templates…" after "+ Nova música" in the Músicas
  list (`Control::TextLook` → `LibraryIntent::TextLook` → the Aparência da letra page).
- The top bar's `Intent::NewSong`/`NewVersion`/`TextLook` and the three `menubar-songs-*` keys
  are gone. `EditorRequest::NewVersionPick` (the "which song?" editor) has no sender now; it stays
  for a draft saved in that mode, with a dead-code allow outside tests.

