# 03 Header order and the Novo fundo button

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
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
