# 04 The strip header and the tile's menu

Status: done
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


Built in `view/backgrounds.rs`. The header is the fold, "Fundos", the playlist and Imagens /
Vídeos; the encaixe `Segmented`, `encaixe_labels`, `encaixe_modes` and `Control::Mode` are gone,
and so is the hover "Visualizar" (`Control::Preview`). A click on a tile no longer has a dead zone
at its foot.

The menu is its own popup per tile (`tile_menu_id`), anchored at the picture's centre and opening
upward (`RectAlign::TOP_START`), so it lands where the draft puts it. "Encaixe do arquivo" is the
item menu's `encaixe_menu` drawn through `show_entries`; a submenu row cannot carry a separator, so
the kit gained `MenuBody::separator()` (the item's hairline, now one `menu_separator` helper).
Labels: `bg-menu-use`, `bg-menu-remove`; `bg-preview` is now "Visualizar" / "Preview". The
encaixe is written onto the selection by the existing `apply_background_intents`, which
`background_gestures_match_the_deck_and_leaving_the_tab_clears_the_set` covers for two tiles.

Tests: `each_tile_menu_entry_pushes_its_intent`,
`the_tile_menu_stays_inside_the_window_for_the_first_and_the_last_visible_tile` (1280×680 and
960×510, both languages, submenu open) and
`the_header_fits_without_the_encaixe_at_1280_and_960_in_both_languages`.

Look, `monitors-built` against `monitors-song` and `monitors-tile-menu`, 1080 and 680, both
languages. The header matches. The menu's place, entries, "F4", the hairline and the
"Preencher" / "Fill" value match. Differences:

- The kit row is 30 against the reference's 28, so the menu is 14 px taller and its top sits
  that much higher over the slides' search row. Same as part 03.
- The kit frame is the raised menu with a shadow; the menu is 13 px wider (frame padding).
- The chosen tile's outline is outside the picture here, inside in the reference: ticket 05.
