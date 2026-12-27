# 81 Nova música: choose what the first lines are, and the lines per slide

Status: built
Priority: P2
Size: M
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-new-song-*.png`

## Problem

Asked for by the owner, 2026-12-27: "ao adicionar nova música, 'música na primeira linha' should be untickable, e 'autor na segunda linha' deveria também ser outra opção, que ao adicionar podemos desligar. Precisamos também poder definir o split de linhas ali, de maneira fácil."

- "Nova música" always takes the first line as the title (`Song::from_new_paste`, `patmos-core/src/song.rs`). A paste that starts with the lyrics loses its first line to the title.
- Lyrics copied from a site often have the author on the second line. It becomes the first line of the song, and goes on the wall. The song has a field for it (`Song::artist`), which this page never fills.
- The page says "FICA ASSIM · 2 LINHAS POR SLIDE" but cannot change it. The operator has to save, open the song and change it there.

## What

- **Título na 1ª linha**, on by default. Off, the first line stays in the lyrics, and the title field suggests that line, so saving is never blocked. A title typed by hand always wins.
- **Autor na 2ª linha.** On, the line leaves the lyrics and fills an "Autor" field, which can be corrected. It starts on when the second line stands alone right under the title, with a blank line after it, and off otherwise, so a line of the lyrics is never taken without being asked. Once the operator touches it, it stays as they put it. With "Título na 1ª linha" off it is off and dimmed.
- **Linhas por slide**, right above the preview: Estrofe, 1, 2, 3, 4, the same control and meaning as in the song's page (`SPLITS`, `view/song_page.rs`). One click, and the slides under it change at once. It is saved with the song (`Song::slide_rule`).
- The pasted text is never rewritten by a toggle. Switching back and forth gives the same song.
- The hint in the empty lyrics field says what is on.
- Nothing on the page moves with a toggle (the Still rule).

The draft shows where the two toggles and the split go, with a paste that has an author, one that does not and one that starts with the lyrics.

## Questions for the owner, with the draft

- Should "Linhas por slide" start from the last choice made here, or always from 2? Recommended: the last choice.

## Answers from the owner, 2026-12-27

The recommendations were accepted with the drafts:

- "Linhas por slide" starts from the last choice made there.

## Done when

- The draft is approved and its PNGs are the reference.
- Tests: the four combinations; an author found alone and one not found; a one-line paste; a typed title and author survive a toggle; each split reaches the saved song; a paste changed after a toggle was touched.
- The page fits at 1280x680 and 960x510 in both languages.
- Look: screenshots compared with the reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

- The reading is `Song::from_new_paste_as` with `FirstLines`; `PasteHead` finds the first two lines and says when the second stands alone. A stanza's name ("Refrão:") is never taken as an author.
- With "Título na 1ª linha" off, the title is the first line that is sung, so the song can always be saved.
- What was typed in "Título" or "Autor" wins over the paste, and stays through any toggle.
- The last "Linhas por slide" is kept with the window's settings (`new_song_lines`).
- The words "Título" and "Autor" in the lyrics are `TextArea::tags` in the kit. They follow the lines when the text scrolls or wraps.
- The list "SEÇÕES ENCONTRADAS" left the page, as in the draft. Each slide of the preview names its section.
- Built screen: `ux-new-song-built`, at 1080, 680 and 510 in both languages.

Differences from the reference:

- "Adicionando em Louvor" stays in the header, and Enter's key on the main button. The draft left them out.
- The second choice reads "1 linha", and the captions are in capitals, as in the song's page.
- The lower right corner of the built pictures shows two bars, one over the other. That is the frame of the design screens, not the application.
