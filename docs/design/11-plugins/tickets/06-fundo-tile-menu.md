# 06 Fundo animado: the tile menu

Status: done
Blocked by: 05
Design: ../reference/plugins-fundo-menu-<lang>-<h>.png, ../notes.md#the-page-fundo--changed--off--menu--favorites

## What

The "…" button and right-click on a tile open a kit `Menu` under the button (draft:
`menu_at` from `centre_design`, items in `fundo`):

- **Editar…**: the editor on this look (ticket 08; disabled until then).
- **Favorito**, with a check when on: `toggle_favorite` on that look, not only the selected one.
- **Exportar vídeo…**: today's export, for that look.
- separator
- **Apagar**, danger: a kit `Confirm` ("Apagar <nome>? Isso não pode ser desfeito."), then
  `Book::remove(id)` (new, in `patmos-backdrop/src/book.rs`). Disabled on the live look.

## Done when

- Behaviour: tests for `Book::remove` (gone, the live look refused, ids not reused); that
  Favorito and Exportar act on the menu's look, not the selected one.
- Look: the reference against `plugins-built`. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- The menu is the kit `Menu` in an `egui::Popup` under the "…" button (toggle) or on right
  click. Apagar asks with a kit `Confirm` and calls `Book::remove`; it is disabled on the live
  look, and `remove` refuses it too.
- Look check: the menu is the kit's, so it differs from the draft's hand-painted menu: the
  check mark is the kit's small blue tick and the rows have the kit's padding. Position and
  entries match.
