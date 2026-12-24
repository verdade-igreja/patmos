# 06 Search fundos by name

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 05
Suggested model: Sonnet
Design: ../reference/fundos-a-search-*.png, fundos-a-search-empty-*.png (and the `fundos-b-` twins
if Gustavo picked `b`), ../notes.md. The drawings use kit `TextInput` without a search icon; add
the icon if the kit gains one, otherwise keep the field as drawn.

## What

A search field in the Fundos header. It filters the open tab and the open playlist by name.

- Kit `TextInput` with the search icon and a way to clear it. The text lives in memory only: it clears
  on restart. It stays when the tab or playlist changes.
- **Shared with part 14:** the matcher goes in `crates/patmos/src/app/fundo_search.rs`, as a pure
  function over a name and a query, using `patmos_library::normalise` (ignores case and accents).
  "Modelos…" (14/09) uses the same one. If 14/09 was built first, the module exists: use it. Leave room for
  the colour match of ticket 08.
- Filter in the app, not in the view. Three places in `app/backgrounds_panel.rs` read the list through
  `files_of_tab`: `backgrounds_data`, `pick_background` (ranges) and `select_all_media` (Ctrl+A). All
  three must see the filtered list. Looks come from `strip_looks` in `app/settings.rs`; match the
  translated name.
- A file the search hides leaves the selection, so a menu action cannot change something that is not
  seen. The live background stays on air when it is filtered out.
- **Leaving the field:** Enter, Esc or a click on a tile. While any text field has the focus, the
  command keys are off (`take_commands` is skipped in `app/mod.rs`), F3 included; Alt+↑ / ↓ and Page Up /
  Down still move the live song. This field is always on screen, so leaving it must be easy. Esc in the
  field only leaves it.
- A new query goes to the first row. No match shows a message in the grid's place.

## Done when

- "graca" finds "Graça".
- No result shows the message, in both languages, and the header does not move.
- The live background stays on air when filtered out. A hidden file is no longer selected.
- Shift ranges and Ctrl+A touch only what the search shows.
- After Enter, Esc and a tile click, F3 works again. The Enter that leaves the field puts nothing on
  air.
- Space in the field types a space and never moves a slide.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundos` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
