# 07 Expanded Fundos view

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 05, 06
Suggested model: Opus
Design: ../reference/fundos-a-expanded-*.png (and the `fundos-b-` twins if Gustavo picked `b`),
../notes.md. The drawings match this ticket: two-line header, rows slot empty.

## What

The expand button in the header makes the panel fill the middle column: the centre and the docked
strip's place.

- The rectangle is the page's: the middle column (`Regions::editor` with a page open). The right column
  is full height, as with a page. The roteiro, Programa, the live rows and the bottom bar stay visible
  and working.
- The header uses two lines. The rows button is not drawn, its slot stays empty. The grid shows as many
  rows as fit. Search, tab, playlist and position carry over both ways.
- The state is in memory only. The app never starts expanded.
- **It closes with** the same button (collapse icon), Esc, opening a page or a topic, opening a roteiro
  item, or starting a recording. Esc follows the order of `close_page_on_escape` in `app/mod.rs`: a
  dialog, a menu and a focused text field take it first.
- **Enter:** the slides are hidden, so Enter must not put a hidden slide on air.
  `KeyAction::Centre` in `app/mod.rs` calls `enter_on_song`, `enter_on_deck` and `enter_on_card`. By reading,
  nothing there would know about the expanded view. Not verified: write the failing test first, then
  add the check.
- The notice bar paints above the expanded panel.
- The editor ("Novo fundo", "Editar…") opens over it as it does over the docked strip.

## Done when

- Programa, the live rows, the roteiro and the bottom bar are visible and take clicks while expanded.
- Each way of closing has a test. Esc in the search field leaves the field and does not collapse.
- Enter does nothing to the hidden centre. Alt+↑ / ↓ still move the live song, and F3 still blacks out.
- A notice shows above the panel.
- Expanding and collapsing keeps the first visible tile in view and does not touch the output.
- A saved session that ended expanded starts docked.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundos` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
