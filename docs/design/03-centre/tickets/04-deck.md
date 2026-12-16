# 04 The deck: a grid from the top

Status: open
Blocked by: 02
Design: ../reference/centre-deck-pt-br-1080.png, ../notes.md#each-kind

## What

In `crates/patmos/src/app/view/viewer.rs`; the draft is `deck` and `add_tile` in `centre_design.rs`.

- **The grid** starts under the header (inset `space::LG`) and scrolls; no vertical centring.
  Cards are 16:9, `space::MD` gaps, `space::XS` inside; the card width follows today's zoom
  (`DECK_MIN_W` = 200 is the default zoom at 1080). The number on a `surface.scrim` chip
  top-left (`NUMBER_W` = 22 × `BADGE_H` = 18).
- **Colour:** live = amber outline + "AO VIVO" badge top-right in the picture; selected = blue
  1 px; rest = hairline. Today's blue live card goes.
- **Add:** the last tile is dashed (1 px `border.control`, `DASH` = 4), `Icon::Plus` and
  "Adicionar imagens" in `text.soft`; a click opens the file dialog that today's add uses. Drop
  on the deck stays.
- **Remove:** no "×" on cards (`REMOVE_STROKE` and the hit rect go). A card's right-click menu
  has "Remover imagem" (`Intent::Remove`). Drag to reorder stays, in both modes.
- **Clicks and Enter** through `on_air` (ticket 02). Multi-select (`Intent::Pick`) stays with
  Ctrl/Cmd and Shift, for the item menu's encaixe.
- **Zoom:** the "−  % +" leaves the header; Ctrl/Cmd + wheel over the grid steps `zoom_step`.
- **The control bar goes:** previous / next (the keys do it), interval, loop, rename (item menu,
  ticket 06), the encaixe row and Publicar / Despublicar.

## Done when

- Behaviour: the `card_rects` / `flow` tests updated for the top-anchored grid with the add
  tile last; a test that the add tile's click opens the dialog intent; "Remover imagem" pushes
  `Remove`; Ctrl+wheel changes the zoom.
- Fit: 1280×680 and 960×510: the grid scrolls, no card is cut by the header.
- Look: `scripts/view-screenshots.sh centre-built`; the deck reference matches. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

