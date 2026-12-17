# 03 The song: a slide grid

Status: done
Blocked by: 02
Design: ../reference/centre-song-pt-br-1080.png, ../reference/centre-song-single-pt-br-1080.png, ../notes.md#each-kind, ../notes.md#colour

## What

In `crates/patmos/src/app/view/centre/song.rs` and `centre/mod.rs`; the draft is `song`, `card`
and `badge` in `centre_design.rs`.

- **The grid:** the slides fill the body (the centre under the header, inset `space::LG`), as many
  columns as fit with cards at least `SLIDE_MIN_W` = 280, `space::MD` gaps, scrolling down. A card
  is `space::MD` padding, the heading (`HEADING_H` = 18, strong `TextRole::Caption`, `text.step`),
  `space::XS`, then up to `SLIDE_LINES` = 4 lines at `LINE_H` = 19 in body text. Every card the
  same height.
- **Colour:** live = `LIVE_STROKE` 2 px `emphasis` outline and the "AO VIVO" badge (`BADGE_H` = 18)
  at the heading's right; selected = 1 px `accent.base`; rest = 1 px `border.subtle`; all on
  `surface.card`. Remove the green tag and the blue fill.
- **Clicks and Enter** go through ticket 02's `on_air`. `Intent::Slide { index, double }` stays as
  the view's output; the app applies `on_air` with `!preview_mode`.
- **Remove:** the Normal / Rápido bar and the green "Ao vivo" (`Intent::Quick`, `Intent::GoLive`,
  `Places::go_live`), `show_preview` and the preview band with "Anterior" and "Próximo", the text
  model picker (it moves to the item menu in ticket 06; keep `Intent::Model` handling for it),
  the title row inside the graph. The graph stays hidden by default (`visibility.graph`), and
  when shown it takes a band under the grid, never above it.
- **Keep (see notes.md "Open"):** search stays at the foot of the grid in a fixed slot. The
  card's edit moves from the hover pencil to the card's right-click menu, "Editar texto", which
  opens today's edit box in place.

## Done when

- Behaviour: tests for the grid's columns at a few widths; that a click with the switch off
  selects and with it on goes live (through `on_air`); that the right-click "Editar texto"
  pushes `BeginEdit`; the old Rápido and preview tests updated or removed.
- Fit: 1280×680 and 960×510, both languages: the grid keeps at least one column and the search
  slot; no card overlaps.
- Look: `scripts/view-screenshots.sh centre-built`; the song references match. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- The grid is `centre/song.rs`. Columns are `(width + gap) / (SLIDE_MIN_W + gap)`, at least one, from the body inset by `space::LG`. Every card is the same height. Live is a 2 px `emphasis` outline and the `song-live-tag` badge ("AO VIVO" / "LIVE") at the heading's right; selected is 1 px `accent.base`; the rest are 1 px `border.subtle`. Live wins over selected.
- A click emits `Intent::Slide { index, double }`. The app runs that, and Enter on a card, through `on_air` with `!preview_mode`. Enter with nothing selected is not a card gesture and does not call `on_air`: it selects the card after the live one, or the first.
- The Normal / Rápido bar, the green "Ao vivo", the preview band and the text model picker are gone. `Intent::Model` stays for ticket 06. The graph stays off unless `visibility.graph` is on, and then it is a band under the grid.
- Search stays at the foot of the grid. The card's right-click menu, "Editar texto" / "Edit text", opens today's edit box in that card's rectangle. Bold, italic and emphasis share the bottom row with Update and Cancel, so the line being edited keeps a full text row.
- Look check, `scripts/view-screenshots.sh centre-built`, against `centre-song` and `centre-song-single` (1080, both languages): four columns, the live card's amber outline and badge, and the blue selection only with the switch off, match. One difference, on all four: a search field sits at the foot of the grid ("Buscar nos slides" / "Search slides", with the up and down arrows), in the band the references leave empty (y 852–884). notes.md Open keeps today's field there. It does not cover a card.

