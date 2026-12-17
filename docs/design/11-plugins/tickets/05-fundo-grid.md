# 05 Fundo animado: the head, the filter and the grid

Status: done
Blocked by: 01
Design: ../reference/plugins-fundo-<lang>-<h>.png, ../reference/plugins-fundo-off-<lang>-<h>.png, ../reference/plugins-fundo-favorites-<lang>-<h>.png, ../notes.md#the-page-fundo--changed--off--menu--favorites

## What

Replaces today's Plugins page body (the switch, the "Biblioteca" pages, "Vazio" slots, the green
"Ao vivo"). Draft: `fundo` and `look_tile` in `view/settings_design.rs`. App: `app/settings.rs`
(`plugins_page`), `backdrop.rs`.

- **Head**: amber `DOT` (8) and "Ao vivo atrás das letras: <nome>", or the off sentence; Outline
  **Desligar** right, disabled while off (it calls `set_on(false)`). The help line under it.
- **Filter**: kit `Segmented`, `FILTER_W` 736: Todos, Favoritos, Marinho, Azul, Dourado, Verde,
  Violeta, Neutro. `backdrop.rs` gets one filter (all / favourites / a family) in place of
  `family` + `favorites_only`. Outline **Novo fundo…** with Plus on the right (ticket 08 opens the
  editor; until then it is disabled).
- **Grid**: the area left of the quick panel (`EDIT_W` 380 + `space::XXL`), `TILE_COLUMNS` (4)
  per row, `space::LG` gaps, vertical scroll. No pages: drop `PAGE`, `turn_page` and the empty
  slots. A tile: 16:9 picture, `radius::MD`; live → `LIVE_STROKE` (2) `emphasis` outline and the
  "Ao vivo" pill; selected and not live → the same width in `accent.base`; name row `TILE_NAME_H`
  (28) with a star when favourite and a Ghost Dots IconButton (ticket 06 fills its menu).
- **Tile pictures**: one still frame per look, rendered once with `paint_preview` into a cached
  texture, refreshed when the recipe changes. (Open in the notes: no moving tiles.)
- **One click** on a tile selects it and puts it live (`put_live` with its stored name).
- Today's "Fundo gerado" switch and the green "Ao vivo" button go.

## Done when

- Behaviour: tests that a click puts that look live and turns the layer on; that Desligar turns
  it off and keeps the selection; that each filter keeps the right looks; that a tile's rectangle
  is the same live, selected or neither.
- Fit: 1280×680 and 960×510, both languages; 4 columns fit at 680.
- Look: the three references against `plugins-built`. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- Built in `view/fundo.rs`; `backdrop.rs` keeps one `filter` (0 all, 1 favourites, 2.. a
  family) and drops pages, `PAGE`, `turn_page` and the empty slots. Looks keep the order they
  were added.
- Look check against `plugins-built`: `fundo`, `fundo-off` and `fundo-favorites` are
  pixel-identical to the references in both languages and frames.
- The grid scrolls with a plain `egui::ScrollArea`, so the settings fit test (which measures
  the page scroll) does not count it.
- The page opens on the live look, unchanged: swatch changes not used are not kept across a
  restart.
