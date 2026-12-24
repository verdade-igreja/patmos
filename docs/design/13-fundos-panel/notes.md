# 13 Fundos panel

Gustavo said on 2026-12-24 to build the tickets. Ticket 01 drew the design screens. The PNGs
are in `reference/`. He has not approved them yet, and he has not picked `fundos-a` or `fundos-b`.

What he asked for: the panel reaches the right edge of the app and the right column gets shorter;
a choice of how many rows are shown (default 1); search by name and by colour; the Imagens / Vídeos /
Animados / Gerados menu on the left, right at every window size; a horizontal slider; up and down arrows on the
right to move one row; an expand button that fills the centre; "Novo fundo" as a button in the header.

## Decisions (approved 2026-12-22)

1. **Horizontal slider:** a position bar under the tiles; dragging it runs through all the fundos.
2. **Arrows and mouse wheel** move exactly one row. Bar, arrows and wheel share one position.
3. **Rows:** a header button, "1 linha ▾", with a menu of 1 to 4. The choice is saved. A choice that
   does not fit the window is greyed out (a 1280×680 window is expected to fit 2).
4. **Colour search:** typing "azul" finds names with "azul" and pictures that are mostly blue. A
   button offers about 8 colours.
5. **A video's colour** comes from its thumbnail (its first frame).
6. **Search covers** the open tab and the open playlist. It clears on restart.
7. **Expanded** covers the centre and the docked panel's place. The roteiro, Programa, the live text
   list and the F-keys stay visible.
8. **Leaving expanded:** the same button, Esc, or opening a roteiro item or a page. The app never
   starts expanded.
9. **"Novo fundo"** shows on all four tabs and always opens the animated editor.

Header order: fold, "Fundos", Imagens / Vídeos / Animados / Gerados, playlist, search, colour, rows, Novo fundo,
expand.

On Animados the playlist slot stays empty. On Gerados the playlist shows: those stills are ordinary
images.

**Proposed, used in the drawings:** after "Novo fundo" from Imagens or Vídeos, saving stays on that
tab. Gustavo still confirms this at the review.

## Critique of today's strip

Looked at `today-panels-fundos-animados-*-1080.png`.

- **Still.** The strip sits only under the centre (724 wide at 1280). The last tile is cut, so the
  row is not a set of whole tiles. On Animados an empty hole sits before the kind tabs, because the
  playlist is drawn first.
- **Five minutes.** Task 4 (change a song's background) is one click on a tile, but finding a named
  fundo needs a sideways scroll. There is no search, no row count, no expand.
- **Tally.** The live look has the amber outline. Good.
- **Dimmed, never gone.** The playlist slot stays empty on Animados. Good.
- **One widget per kind.** "Novo fundo" is a dashed tile in the row, not a header button.
- **Glance.** One short row. Most of the library is off-screen.
- **Gerados.** Today's strip has no fourth tab. Shipped stills would sit among Imagens, or nowhere.

The drawings fix those: full width to the window edge, whole 16:9 tiles, header button for Novo fundo,
search, rows, arrows, a bar, expand, and a Gerados tab after Animados.

## Design screens

- `fundos-a`: position bar under the tiles (the default reading of the horizontal slider).
- `fundos-b`: tile-size slider under the tiles.

Draft layout: `crates/patmos/src/app/view/fundos_design.rs`. Fixture:
`crates/patmos/src/app/design/fundos.rs`. Product views are unchanged.

Frames `1080` (1920×1080) and `680` (1280×680), pt-BR and en. PNG names follow the harness:
`fundos-a-<state>-<lang>-<tag>.png` and `fundos-b-<state>-<lang>-<tag>.png`.

### States

| State | What it shows |
| --- | --- |
| `docked-1` | One row of images. Cruz / Cross is on air. |
| `docked-2` | Two rows. |
| `docked-4` | Four rows where they fit (1920×1080). At 1280×680 only two fit: the button still says "4 linhas" / "4 rows", the saved choice. |
| `expanded` | The panel fills the middle column. Two-line header. Rows slot empty. Right column full height. |
| `search` | Query "azul" / "blue". Two name matches. Colour button unlit (this is a name search). |
| `search-empty` | Query "xyzzy". Message "Nenhum fundo encontrado." / "No backgrounds found." Header does not move. |
| `animados` | Animados tab. Playlist slot empty. Live look "Raios de luz" / "Light rays". Programa says the same. |
| `gerados` | Gerados tab. Twelve shipped stills, flat colours and soft dark gradients. "Noite" / "Night" is on air. Playlist shows. |
| `page` | Song editor open. Strip hidden. Right column full height. |

### Consts (scale 1)

From `view/fundos_design.rs`:

| Const | Value |
| --- | --- |
| `PAD` | `space::MD` (8) |
| `GAP` | `space::SM` (6) |
| `HEADER_H` | `size::CONTROL` (32) |
| `CAPTION_H` | `size::CAPTION_H` (18) |
| `PIC_H` | 104 |
| `BAR_H` | 16 |
| `TRACK_H` | `space::XS` (4) |
| `THUMB_MIN` | `size::CONTROL_SM` (24) |
| `THUMB_R` | `space::SM` (6) |
| `ARROW_W` | `size::CONTROL_SM` (24) |
| `PIC_MIN` / `PIC_MAX` | 72 / 140 (`fundos-b`) |
| `CENTRE_MIN` | 160 |
| `LIVE_ROWS_MIN` | 48 |
| `SEARCH_W` / `SEARCH_MIN` | 148 / 96 |
| `PLAYLIST_W` / `PLAYLIST_MIN` | 112 / 88 |
| `NEW_W` | 132 |
| `ROWS_W` | 96 |
| `COLOUR_W` | 72 |
| `KIND_W` / `KIND_MIN` | 400 / 328 |
| `LABEL_W` | 108 |

`strip_height` adds `space::XS` under the bar so the last-row captions are not clipped.

### Measured (scale 1)

- Strip width at 1280×680: **1028**. Right edge equals the window.
- Tiles a row: **5** at 1280, **8** at 1920, after the arrow column.
- Strip height: **202** (1 row), **330** (2 rows), **586** (4 rows at 1080). Today's `STRIP_H` is 176.
- 1280×680 fits **2** rows. 3 and 4 do not: live rows would go under `LIVE_ROWS_MIN`.
- 1920×1080 fits **4** rows.
- With 2 rows at 1280×680, live rows under Programa are **48** tall (`LIVE_ROWS_MIN`).
- Programa keeps its place when the strip grows from 1 row to 2.
- Four-tab header fits at 1280×680 in pt-BR and en (tight widths: search 96, playlist 88, kinds 328).
  "Generated" is the longest tab label.
- Page: strip height 0; right column is the full body (680 − 36 − 32 at 1280×680).

### Colour button (proposed list for ticket 08)

azul / blue, verde / green, amarelo / yellow, laranja / orange, vermelho / red, roxo / purple,
branco / white, preto / black. Gustavo still confirms the eight.

### Generated stills (ticket 09)

Twelve recipes, names in pt-BR and en. Three are flat; nine are a top-to-bottom gradient. All are
dark enough for white lyrics (contrast above 16:1 on the colours drawn).

Noite / Night, Carvão / Charcoal, Ardósia / Slate, Vinho / Wine, Floresta / Forest, Oceano / Ocean,
Crepúsculo / Dusk, Âmbar / Amber, Musgo / Moss, Índigo / Indigo, Brasa / Ember, Névoa / Mist.

The drawings paint the stills in the design fixture. Ticket 09 paints them for real.

## Open

- Gustavo picks `fundos-a` or `fundos-b`.
- Gustavo confirms: after "Novo fundo" from Imagens or Vídeos, stay on that tab.
- Gustavo confirms the eight colours.
- Product tickets add i18n keys for search hint, colour, rows, the empty-search message, and
  "Gerados" / "Generated". The design fixture writes those strings in the draw code.
- Kit `TextInput` has no search icon. Ticket 06 asks for one; the drawings use the field as the kit
  has it today.
- `fundos-b` paints a slim slider: the kit slider is `CONTROL` (32) tall and would overflow the
  16-point bar. If he picks `b`, ticket 04 is the icons only, and 05 uses the kit slider or this
  slim track.
- Expand and collapse icons (`Icon::ArrowsOut`, `Icon::ArrowsIn`) are in the kit so the drawings
  can show them. Ticket 04 still owns the gallery states and the icon tests.
- Ticket 09 still builds the recipes, the painter, and the library files. The `gerados` state is
  drawn here for Gustavo to approve with the rest of 01.

## Tickets

| # | Ticket | Blocked by | Suggested model |
| --- | --- | --- | --- |
| [01](tickets/01-design-screen.md) | Design screen and frozen references | Gustavo's go | Opus, with Gustavo |
| [02](tickets/02-full-width.md) | The panel reaches the right edge | 01 | Sonnet |
| [03](tickets/03-header-and-novo-fundo.md) | Header order and the Novo fundo button | 02 | Sonnet |
| [04](tickets/04-kit-position-bar.md) | Kit: position bar and two icons | 01 | Sonnet |
| [05](tickets/05-grid-and-rows.md) | Grid, rows, arrows, position bar | 03, 04 | Opus |
| [06](tickets/06-search-by-name.md) | Search by name | 05 | Sonnet |
| [07](tickets/07-expanded-view.md) | Expanded view | 05, 06 | Opus |
| [08](tickets/08-search-by-colour.md) | Search by colour | 06 | Opus, Sonnet for the button |
| [09](tickets/09-generated-stills.md) | Generated stills, Gerados tab | 05, 06 | Opus |

02 → 03 and 04 can run side by side.

## Shared with part 14 (the fundo animado editor)

- **"Novo fundo":** 13/03 owns the header button. Part 14 owns the editor it opens
  (`Sheet::Fundo`). The way in, `Intent::NewLook` → `open_fundo_sheet`, does not change.
- **Search:** one matcher serves this panel and "Modelos…" (14/09). It lives in
  `crates/patmos/src/app/fundo_search.rs`. The first of 13/06 and 14/09 to be built creates it;
  the other uses it. The colour classifier follows the same rule between 13/08 and 14/09.

## Not verified

The drawings are still frames. Drag, wheel, the rows menu, and a real thumbnail were not run.
