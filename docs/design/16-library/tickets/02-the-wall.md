# 02 The wall

Status: claimed (Claude, 2026-12-31)
Blocked by: 01
Design: ../reference/library-new-all-pt-br-1080.png, ../reference/library-new-all-pt-br-680.png, ../reference/library-new-typed-pt-br-1080.png, ../reference/library-new-typed-pt-br-680.png, ../reference/library-new-songs-pt-br-1080.png, ../reference/library-new-songs-pt-br-680.png, ../reference/library-new-order-pt-br-1080.png, ../reference/library-new-order-pt-br-680.png, ../notes.md

## What

Replaces `tabs`, `search`, `rows`, `everything`, `media`, `collections` and `tiles` of `view/library.rs`. The song preview and the foot stay until ticket 03.

- From the top, under the page's header: search (`SEARCH_H` 40) with room for "Criar" (`CREATE_W` 116, ticket 05); the kinds with the order and the two view buttons; the results.
- Tiles: 16:9, at least `TILE_MIN_W` 176 wide, or `TILE_SMALL_MIN_W` 132 when the page is under `WIDE` 1000; text `TILE_TEXT_H` 36; gaps `space::LG` across and `space::XL` down. The chosen one has a 2 px ring outside the picture. "+" is over the picture's corner, under the pointer or the keyboard only.
- List: rows of `LIST_ROW_H` 48 with a picture `LIST_PICTURE_W` 64 wide. The chosen row is `accent.bg`, with no border.
- The kinds are words with a soft plate under the one shown: no line and no count. It is a new kit widget, with its page in the gallery: `segmented` has segments of one width, and these words are too different in length.
- The order menu: "Usados há pouco", "Por nome"; then "Uma coleção…" and "Uma cor…". With a filter on, the button says it ("Culto"), and the menu has "Mostrar tudo".
- The icons are already in the kit (`Icon::Waves`, `Megaphone`, `FilmStrip`, `SquaresFour`, `Rows`, `Sliders`, `Shuffle`, `Export`).
- A song's picture is its first slide, drawn once at tile size and kept, not laid out in each frame. Until ticket 07 it is on black.
- Arrow keys, Shift, Ctrl/Cmd, Enter, the right-click menus, dragging files in and Ctrl/Cmd+F work as they do now (15-ux 17, 72, 82).

## Done when

- Tests: the kinds keep the text; the view chosen is kept for each kind after a restart; only the tiles in sight are built, with 5,000 items; ↑ ↓ ← → over tiles and rows; no rectangle depends on hover, choice or text.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

- 2026-12-31: the kit widget for the kinds is built (`patmos_kit::kinds`, gallery page "Menus"). The wall in `view/library.rs` is next.
- 2026-12-31: "Tudo" is the wall (`view/library/wall.rs`): every kind but the fundos animados in one
  grid, by last use, with the found line, "No roteiro", "+", the arrows, Shift, Ctrl/Cmd, Enter and
  the right-click menus. The grouped rows and "Ver todas" are gone. Still to do: the kinds line
  (with Imagens and Vídeos apart) in place of the tabs, the wall on the other kinds, the list view
  and the two view buttons, the order menu with collections and colour, and the fit and look checks
  against the draft's PNGs. A song's picture is its first lines as text, laid out by egui's cache,
  not a picture drawn once.
- 2026-12-31: the kinds line replaces the tabs, with Imagens and Vídeos apart (the joined filter of
  Mídia is gone). Mídia opened from a menu shows both and lights neither.
- 2026-12-31: the order button of "Tudo" has "Usados há pouco" and "Por nome". "Uma coleção…",
  "Uma cor…" and the button on the other kinds are still to do.
- 2026-12-31: "Tudo" has the list view and its two buttons, and keeps the view after a restart
  (`ui_library_list`). The other kinds have no buttons yet.
- 2026-12-31: Letras (opens as a list, as the design says), Imagens, Vídeos and Slides have both views, with their own one
  kept (`ui_library_list`, one bit for each). The dashed "new" entries are the last tiles until
  ticket 05; the collection chips and "Importar…" stay above Imagens and Vídeos until ticket 05 and
  the order menu's collections. Anúncios is still its list and editor. Still to do: the order menu
  with collections and colour, order on the other kinds, the song picture drawn once, and the fit
  and look checks.
- 2026-12-31: the order menu of "Tudo" has "Uma coleção…" and "Uma cor…", and the button says the
  filter. "Mostrar tudo" is a retired word (15-ux/15), so the entry reads "Tirar o filtro". The
  open menu was not compared with `library-new-order`.
- 2026-12-31: `every_kind_fits_the_small_windows_in_both_languages` covers the fit at 1280x680 and
  960x510, wall and list, in both languages (menus closed).

Look, 2026-12-31 (Claude): the built library at 1920x1080 (app on a virtual screen, sample data,
pt-BR) was compared with reference/library-new-all-pt-br-1080.png. Same parts in the same places.
Differences, left as they are:
- Five tiles across, where the reference has four larger ones.
- Sample data had no song, video or announcement, so their tiles were not compared.

2027-01-01 (Claude): Letras, Imagens, Vídeos and Slides have the order button too, with "Usados há
pouco" and "Por nome" (one choice for all tabs; the filter by collection or colour stays on
"Tudo"). While something is typed the best answers stay first. Letras now opens by last use, as
the design says, where it listed by name.

2027-01-01 (Claude): the view kept after a restart is covered by the `ui_state` round-trip test, and the four arrows over the tiles by `the_four_arrows_move_over_the_tiles_of_the_wall` (← and → act once ↑, ↓ or Tab entered the grid, as 15-ux/82 says).

Look, 2027-01-01 (Claude): Letras as a list was compared with reference/library-new-songs-pt-br-1080.png. Its rows were bare titles; they now have the picture of what is behind the words (black when nothing is), and under the title "No roteiro" or the author and first lines, in place of the small run-order icon. Seen in the running app on a virtual screen with sample data (no song there has an author or a background, so those two were not seen drawn). Left different: two columns at 1920 where the reference has one.
