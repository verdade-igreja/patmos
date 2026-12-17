# 04 The deck: a grid from the top

Status: done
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

- The grid is `viewer::show_deck`. It starts inset by `space::LG` under the header and scrolls. Cards are 16:9, `space::MD` apart, `space::XS` inside. Width follows the zoom; `DECK_MIN_W` (200) is the default. The number sits on a `surface.scrim` chip, `NUMBER_W` by `BADGE_H`.
- Live is a 2 px `emphasis` outline and the `song-live-tag` badge ("AO VIVO" / "LIVE") in the picture. The chosen card, and a media multi-select, are 1 px `accent.base`. The rest are 1 px `border.subtle`. Live wins. The picture stays inset by `space::XS` in every state, so the live stroke does not move it.
- A click emits `Intent::Slide`. The app runs that, and Enter on a selected card, through `on_air` with `!preview_mode`, only while a deck is open. Enter with nothing selected is not a card gesture and does not call `on_air`: it selects the card after the live one, or the first. Either way the file selection becomes that one card, including when the click goes on air, so a Ctrl/Cmd set does not stay blue. While a recording is open, `recording::pointer_allowed` refuses a gesture `on_air` turns into GoLive, and that click changes neither the file selection nor the preview. Ctrl/Cmd and Shift still emit `Intent::Pick`.
- The "×", the "− % +" and the deck control bar are gone. `flow` went with that bar. Ctrl or Cmd and the wheel over the grid steps `zoom_step`. A notch on Ctrl is smoothed over the next frames; while Ctrl or Cmd is still held over the grid that remainder is cleared, so the grid does not scroll after the zoom. A right click opens "Remover imagem" / "Remove image", which pushes `Intent::Remove` unless it is the last image. Drag to reorder stays, in both modes.
- A loaded photo is painted with the picture's corner radius, so a 16:9 image does not cover the rounded corners. Pending and film cards stay a flat `surface.control` fill.
- The add tile is last and dashed. A click opens `DialogRequest::AppendDeckImages`, the same picker as a new deck, and the paths are appended to this deck. Drop on the deck stays. Video, image and announcement keep today's viewer until ticket 05.
- Look check, `scripts/view-screenshots.sh centre-built`, against `centre-deck` (1080, both languages): five columns, the dashed add tile, the hairline cards and the amber live outline match. One difference, on both: the live card's picture, number and badge sit 2 px closer to the outline. The reference insets that picture by an extra `LIVE_STROKE`. 2320 differing pixels in pt-BR and 2058 in en, all inside that card (x 816–1039, y 110–235).
- Against `centre-deck-menu` (1080, both languages): the same live-picture inset, and the header "⋯" still opens today's run-order menu (Subir / Descer / Remover, Move up / Move down / Remove). The reference menu (Encaixe do arquivo, Tempo por imagem, Repetir no fim, Renomear…, Remover do roteiro / File's fit, Time per image, Repeat at the end, Rename…, Remove from the run order) is ticket 06.
- Open: egui treats Ctrl as a match for the Command zoom modifier, so a Ctrl wheel may never become scroll; zeroing `smooth_scroll_delta` while Ctrl or Cmd is held also drops a scroll that was already in progress. A photo that is not 16:9 is rounded on the fitted image rectangle, which is inside the picture, and an image only slightly wider than 16:9 can still cover a few pixels of the picture's rounded corner. Next, auto-advance and the header publish still leave a Ctrl/Cmd set blue; the file-selection test covers a plain click, not Enter.

