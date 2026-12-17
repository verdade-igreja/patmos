# 04 The strip header and the tile's menu

Status: open
Blocked by: 01
Design: ../reference/monitors-song-pt-br-1080.png, ../reference/monitors-tile-menu-pt-br-1080.png, the same at 680 and in en, ../notes.md#the-tiles-menu

## What

Draft: `strip` in `view/monitors_design.rs` and the menu in `design/monitors.rs`. Real view:
`view/backgrounds.rs`.

- **Header:** the fold, "Fundos", the playlist button, Imagens / Vídeos, at today's widths
  (`header_widths`). Remove the encaixe `Segmented` (`encaixe_labels`, `encaixe_modes`,
  `Control::Mode`, the header's `Intent::SetEncaixe`).
- **The hover "Visualizar" button goes** (`Control::Preview`, the preview strip over the tile).
- **The tile's right-click menu**, the kit `Menu` with values and submenus as the part 03 item
  menu uses (`MENU_W` 264, `MENU_ITEM_H` 28), opening upward from the tile when the strip is at the
  foot of the window:
  1. "Usar como fundo" / "Use as background" → `Intent::Publish(key)`
  2. "Tirar fundo" / "Remove background", value "F4" → `Intent::Unpublish`
  3. separator
  4. "Encaixe do arquivo" / "File's fit", value the selection's encaixe (empty when they differ),
     submenu Preencher / Ajustar / Esticar / Original with the current one ticked →
     `Intent::SetEncaixe` on the selection, as today's header did. Reuse the item menu's
     `encaixe_menu` (`view/run_order.rs`) rather than a second copy.
  5. "Visualizar" / "Preview" → `Intent::Preview(key)`
  A right-click still selects the tile first (`Gesture::Right`), so the encaixe applies to it.

## Done when

- Behaviour: update the strip's headless tests: no `Control::Mode`, no `Control::Preview`; each
  menu entry pushes its intent; the encaixe submenu writes onto the selection of two tiles.
- Fit: 1280×680 and 960×510, both languages: the header fits without the encaixe; the menu stays
  inside the window for the first and the last visible tile.
- Look: `scripts/view-screenshots.sh monitors-built`; the strip header in `monitors-song` and the
  menu in `monitors-tile-menu`, 1080 and 680, both languages. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

