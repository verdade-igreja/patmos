# 05 Song: one song page, Nova música, and the live song beside them

Approved by the owner on 2026-12-17. The design screen is `song`:
`cargo run -p patmos --features design -- --design song`. The draft is
`crates/patmos/src/app/design/song.rs`, drawn inside the approved frame of part 01
(`design/bars.rs`, [bars.md](../01-shell/bars.md)). Today's song views are the screen
`today-panels` (states `songs-detail`, `song-editor`, `song-editor-new`, `arrangement`). The
owner's answers are in [session.md](session.md).

The owner's rules for this part:

- **One page per song, in the centre column.** The run order stays on the left and Programa on
  the right. The page saves by itself, Ctrl+Z undoes, and "Pronto" (Esc) leaves.
- **The lyrics are plain text.** `[Verso 1]`, `[Refrão]`, `[Ponte]` lines start sections. The
  order of the sections lives only in the arrangement list. Nobody types codes.
- **A surprise song is built while another is on the wall.** The live song stays in reach:
  its slides as text rows in the right column, and Alt + ↓ / ↑ (also Page Down / Up) work even
  while typing.
- **Hidden for now:** the song graph (developed later), Auto (part 01), and Tom (removed).

## References

Each PNG is the whole window. The centre page and the right column's live rows are binding. The
run order and the bars are context; the bars are binding in part 01. `<lang>` is `pt-br` or
`en`, `<h>` is `1080` (1920×1080) or `680` (1280×680).

| Reference | State |
| --- | --- |
| `reference/song-page-<lang>-<h>.png` | "Casa aberta", version Acústica, the second verse chosen in the arrangement; "Grande é o Senhor" live on slide 2 of 3 |
| `reference/song-new-<lang>-<h>.png` | Nova música from "Adicionar" in Louvor: lyrics pasted, three sections found, six slides |

## The song page (`page`)

- **Header** (`HEADER_H` 48): Ghost "Voltar" with CaretLeft (Esc does the same), a short
  divider, then the **title** (`TextRole::Title`, strong) and the **author** (`text.soft`)
  with a muted Pencil. Both are edited in place: a click turns the text into a borderless text
  box of the same rectangle. On the right: the **version** switch as pills (Original,
  Acústica; the chosen one `accent.bg` with an `accent.base` border), a "+" pill that adds a
  version, and a Ghost Dots button (Aparência, Duplicar, Excluir).
- **Lyrics** (left, `LYRICS_SHARE` 0.46 of the body, at most `LYRICS_MAX_W` 420): one text
  area. `[…]` lines in `text.muted`. Under it, the kit `Segmented` "Estrofe · 2 linhas · 3 · 4"
  splits the slides.
- **Arrangement** (right, top): caption "ARRANJO · ARRASTE PARA MUDAR", then one row per step
  (`ARR_ROW_H` 28): a grip, the section name (strong, `ARR_NAME_W` 64), and its first line
  (`text.muted`, ellipsized). The chosen row is `accent.bg` with an `accent.base` border. Rows
  are dragged to reorder and dragged out to remove; "+ Adicionar seção" (`accent.light`) ends
  the list and offers the sections of the lyrics.
- **Slides** (right, under it): caption "SLIDES · n", then a grid, three across under
  `FOUR_UP_W` 520 design points and four above it, each "n · Seção" over a 16:9 picture. The
  chosen step's slides are outlined in `accent.base` (2 px) with a blue caption. They update as
  the lyrics are typed. The grid scrolls.
- **Foot** (`FOOT_H` 52): "Alterações salvas · Ctrl+Z desfaz" in `text.muted`; Default
  "Pronto" with the Esc cap, `PRONTO_W` 132.

## Nova música (`new`)

- Header: "Voltar", the title "Nova música"; on the right an Outline "Adicionando em Louvor" with
  CaretDown, a menu of the run order's sections (from the "Adicionar" that opened the page).
- "1 COLE A LETRA": one text area. Paste anything.
- "2 CONFIRA": "Título (da 1ª linha)" as a field; "SEÇÕES ENCONTRADAS" rows (name, then "4
  linhas" or "repete o Verso 1"); "FICA ASSIM · 2 LINHAS POR SLIDE" and the slides.
- Foot: "Esc descarta."; "Só salvar" (Secondary) puts it in the library only; Default "Salvar e
  adicionar em Louvor" with the ↵ cap is the main action. Added, the song goes into the chosen
  section, right after the live item when the live item is in that section, and is selected.
  Nothing goes on the wall by itself.

## The live song in the right column (every state, not only with a page)

- Under Programa (its slot is unchanged), the Próximo picture is gone. In its place: the live
  song's title (strong, `text.soft`) with "2 / 3" on the right, then one row per slide: the
  section caption, then its lines in `TextRole::Small` (`LIVE_ROW_PAD` 6, `LIVE_LINE_H` 16).
  The slide on the wall is `warm_fill` with a 2 px `emphasis` border and an amber caption; the
  others are `surface.card` with `border.subtle`. A click puts that slide on the wall. The list
  scrolls to keep the live row in view.
- When the live item is not a song (video, deck, announcement), the rows show what the run
  order shows for it today; with nothing live, the area is empty.
- **Keys:** Alt + ↓ / Alt + ↑ (⌥ on a Mac) and Page Down / Page Up move the live song one slide,
  even while a text box has the focus. Alt + ← / → is not used: on a Mac it jumps by word.
- **Bottom bar:** while a page covers the centre, "Alt ↑ Anterior" and "Alt ↓ Próximo slide"
  sit at the bar's right end (key caps wide enough for their text).

## Open

- The live rows when the live item is a deck with many pictures: text rows or small thumbnails.
- Tom stays in the data (Emet may send it) but no page shows it.
