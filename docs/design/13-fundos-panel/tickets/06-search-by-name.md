# 06 Search fundos by name

Status: done. Gustavo said on 2026-12-24 to build all tickets.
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

The Fundos header has a kit `TextInput` in the design search slot. The query lives in
`bg_search` on the app, memory only: a restart starts empty, and a tab or playlist change
keeps it. `fundo_search::name_matches` folds case and accents with `patmos_library::normalise`.
Ticket 08 can add a colour match beside it. The app filters files and looks; the view draws
what it is given. `backgrounds_data`, `pick_background` and `select_all_media` all read the
filtered list. A hidden file leaves the selection. The live background stays on air.
Enter, Esc or a tile click leaves the field. Esc only leaves; it does not clear. A new query
goes to the first row. No match shows "Nenhum fundo encontrado." / "No backgrounds found."
and the header stays put. "graca" finds "Graça".

`scripts/view-screenshots.sh fundos` writes `target/design/fundos/fundos-<state>-…`. Each
built PNG was opened next to the matching `fundos-a` reference.

Look, built next to `fundos-a`:

- Search, 1280×680 and 1920×1080, pt-BR and en: field shows "azul" / "blue", two name
  matches (Céu azul / Horizonte azul, Blue sky / Blue horizon). Programa still says
  Fundo: Cruz / Background: Cross. Header order matches: playlist, search, then the
  reserved colour gap, rows, Novo fundo. Explained: colour and expand stay empty (08, 07).
  Image tiles are pending grey swatches; the design paints invented colours. The field
  has no search icon and no clear button: kit `TextInput` has neither, and the drawings
  use the field as the kit has it. The position bar is dimmed because two tiles fit in
  one row; the design paints the bar blue.
- Search-empty, same frames and languages: query "xyzzy", message in both languages,
  header unmoved. Same later-ticket gaps. The position bar is dimmed on the empty grid;
  the design paints it blue.
- Docked-1, docked-2, docked-4, Animados, Gerados: the search field now shows the hint
  "Buscar" / "Search" in its design place. Same later-ticket gaps, pending image
  swatches, and Gerados still empty until 09. Animados look names still carry the
  product star the drawings omit.
- Page: strip hidden. Matches. Search is not on this screen.
