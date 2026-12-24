# 07 Expanded Fundos view

Status: done. Gustavo said on 2026-12-24 to build all tickets.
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

The expand button fills the middle column. `Regions::fundos` is the page middle
(`editor` with a page open). The right column is full height. Roteiro, Programa,
the live rows and the bottom bar stay. The header is two lines; the rows button
is not drawn and its slot stays empty. The grid shows every row that fits.
Search, tab, playlist and `first_tile` carry over both ways. Expanded lives in
`bg_expanded` in memory only; a restart starts docked.

It closes with the same button (collapse icon), Esc, a page, a topic, a roteiro
item, or a recording. Esc uses `close_page_on_escape`: a dialog, a menu and a
focused text field take it first. `any_popup_open` is false at the start of the
frame, so the menu check is `Popup::is_any_open`. Enter goes through
`enter_centre`, which returns while expanded. The notice paints after the
expanded panel. Novo fundo opens the editor sheet over it.

`scripts/view-screenshots.sh fundos` writes `target/design/fundos/fundos-<state>-…`.
Each expanded PNG was opened next to the matching `fundos-a` reference.

Look, built next to `fundos-a-expanded`:

- 1280×680 and 1920×1080, pt-BR and en: middle column, two-line header, collapse
  icon on the first line, search and Novo fundo on the second, rows slot empty,
  3 tiles a row at 1280 and 6 at 1920, as many rows as fit, arrows and position
  bar, Cruz / Cross live. Roteiro, Programa, live rows and the bottom bar match.
  Explained: the colour button stays empty (08); its reserved gap keeps search
  and Novo fundo in the design place. Image tiles are pending grey swatches; the
  design paints invented colours.

Choices the ticket did not name: follow `fundos-a`. Expand and collapse tips are
`bg-expand` / `bg-collapse`. Folding while expanded collapses, then folds.
Expanding while folded opens the strip. Toggle expand is ignored while a page or
a recording is open. Browse memory keeps `first_tile` across expand and collapse
and snaps to the row start only after the operator moves the grid.

Tests that failed before the fix and pass now:
`enter_does_nothing_to_the_hidden_centre_while_fundos_is_expanded` (Enter picked
hidden card 2),
`escape_collapses_expanded_fundos_after_a_dialog_a_menu_and_a_text_field` (Esc
collapsed while the playlist menu was open). Also passing:
`expanded_fundos_is_the_middle_column_and_the_right_column_is_full_height`,
`expanded_keeps_programa_live_rows_roteiro_and_the_bottom_bar_clickable`,
`a_notice_paints_on_the_expanded_panel`,
`the_expanded_header_fits_at_1280_and_960_in_both_languages`,
`expanding_and_collapsing_keeps_the_first_visible_tile_in_view`,
`escape_in_the_expanded_search_leaves_the_field`,
`expand_and_collapse_toggle_the_panel_and_leave_the_output_alone`,
`search_tab_and_playlist_carry_over_expanding_and_collapsing`,
`opening_a_page_a_roteiro_item_or_a_recording_closes_expanded`,
`opening_a_topic_closes_expanded_and_leaving_it_does_not_restore_it`,
`a_saved_session_that_ended_expanded_starts_docked`,
`novo_fundo_opens_the_editor_over_the_expanded_panel`,
`alt_arrows_and_f3_still_work_while_fundos_is_expanded`.

Not verified: a click in a real operator window; drag and wheel; pixel compare of
the PNGs (the orchestrator does that).
