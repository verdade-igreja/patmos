# 12 Remove the code of Configurações ▸ Fundo animado

Status: open
Blocked by: none
Design: ../notes.md

## What

The page cannot be reached since 15-ux/47, but its code is still there: `Topic::Plugins`,
`Page::Plugins` and the grid in `view/settings.rs` and `view/fundo.rs`, `PageName::Plugins` in
Ctrl/Cmd+K, and the design screens that draw it. The fundo editor sheet still reads part of the
same data (`plugins_page`), and about forty view tests of the editor are written through the page,
so they move to the sheet first.

## Done when

- The editor's tests draw the sheet, and none of them is lost.
- `Topic::Plugins` and the code only the page used are gone, with their strings.
- `scripts/check.sh` passes.

## Notes from implementation
