# 03 Header order and the Novo fundo button

Status: done. Gustavo said on 2026-12-24 to build all tickets.
Blocked by: 02
Suggested model: Sonnet
Design: ../reference/fundos-a-docked-1-*.png, fundos-a-animados-*.png, fundos-a-gerados-*.png,
fundos-b-docked-1-*.png, fundos-b-animados-*.png and fundos-b-gerados-*.png (made by 01), ../notes.md.
Until Gustavo picks a or b, match the header both share.

## What

- `header` in `crates/patmos/src/app/view/backgrounds.rs`: the order becomes fold, "Fundos", Imagens /
  Vídeos / Animados / Gerados, playlist, then on the right Novo fundo. Reserve the places of search, colour,
  rows and expand from the design, but draw nothing there until their tickets.
- Today the playlist sits before the kinds, so on Animados an empty hole shows before them. With the
  kinds first, the playlist's slot is still kept, empty, on Animados (Still rule). On Gerados the
  playlist shows.
- **Novo fundo** is a kit `Button` with `Icon::Plus` (`bg-new-look`), on all four tabs. It pushes the
  existing `Intent::NewLook`: `apply_background_intents` in `app/backgrounds_panel.rs` runs
  `SettingsIntent::BackdropNew` and `open_fundo_sheet`. It always opens the animated editor; it never
  imports a file.
- Remove the dashed tile: `new_look`, `DASH`, `DASH_GAP`. `Control::NewLook` now names the button.
- The tab does not change when the editor opens or saves. Ticket 01 used that proposed default;
  Gustavo still confirms it at the review.

Shared with part 14: that part rebuilds the editor behind the button (`Sheet::Fundo`). Do not change
the editor here, and keep `NewLook` and `open_fundo_sheet` as the way in. "Novo fundo…" in Configurações >
Fundo animado stays.

## Done when

- The header rectangles are the same on all four tabs (extend
  `the_header_rects_are_the_same_on_the_three_tabs`).
- The four-tab header fits at 1280×680 in pt-BR and en.
- The Animados row starts with the first look. `animados_lists_novo_fundo_then_every_look_the_size_of_a_file_tile`
  and `novo_fundo_opens_the_sheet_and_closing_it_keeps_nothing` are rewritten for the button.
- The button opens the editor from every tab, and a look saved there shows on Animados.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundos` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

Header order is fold, Fundos, Imagens / Vídeos / Animados / Gerados, playlist, then Novo fundo
on the right. Search, colour, rows and expand keep the design widths and stay empty. Tight
widths start below 1040, as in `fundos_design.rs`. On Animados the playlist slot stays empty.
On Gerados the playlist shows and the row is empty (ticket 09). The tab is saved as
`BackgroundTab::Generated`.

Novo fundo is a kit `Button` with `Icon::Plus`, `Purpose::Plain`, on all four tabs. It still
pushes `Intent::NewLook`. The dashed tile, `DASH` and `DASH_GAP` are gone. Opening or saving
the editor leaves the tab where it was.

`scripts/view-screenshots.sh fundos` writes `target/design/fundos/fundos-<state>-…`. The
`--compare` names are `fundos-a-…`, so each built PNG was opened next to the matching
`fundos-a` reference by hand.

Look, built next to `fundos-a`:

- Docked-1, 1280×680 and 1920×1080, pt-BR and en: header order matches. Four tabs fit.
  Novo fundo is on the right. Explained, later tickets: no search, colour, rows or expand
  (05, 06, 07, 08); strip still 176, last tile cut, no arrows or position bar (04, 05);
  tiles are today's Cruz / Céu stills, not the design colours.
- Animados, same frames and languages: playlist slot empty, row starts with the first look,
  no dashed tile. Looks are the stock book (Raios de luz live). Same later-ticket gaps as
  docked-1.
- Gerados: tab is in the header, playlist shows, row is empty, no crash. The twelve stills
  and "Noite" on a tile are ticket 09. Programa still says Noite / Night from the fixture.
- Page: strip hidden, right column full height. Matches the page references.

Tests that failed on the old header and pass now: `header_widths_switch_at_1040_and_the_widgets_use_them`,
`the_header_fits_without_the_encaixe_at_1280_and_960_in_both_languages`,
`animados_starts_with_the_first_look_the_size_of_a_file_tile`,
`novo_fundo_is_the_header_button_on_every_tab`, `gerados_draws_an_empty_row_and_keeps_the_playlist`,
`tabs_become_intents_and_the_open_tab_is_not_one`,
`the_header_rects_are_the_same_on_the_four_tabs`. Application tests
`novo_fundo_opens_the_sheet_and_closing_it_keeps_nothing` and
`a_look_saved_from_novo_fundo_shows_on_animados_and_the_tab_stays` pass.

Not verified: a click in a real operator window; drag and wheel; pixel compare of the PNGs
(the orchestrator does that).
