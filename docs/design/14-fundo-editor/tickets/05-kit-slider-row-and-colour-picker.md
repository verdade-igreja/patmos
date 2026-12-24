# 05 Kit: slider row and colour picker

Status: done
Blocked by: 04
Suggested model: Sonnet
Design: ../reference/fundo-editor-basico-*.png and fundo-editor-picker-*.png (made by 04), ../notes.md

The design screen draws stand-ins: slider rows with `LABEL_W` 96 and `VALUE_W` 52; picker card
`PICKER_W` 248 × `PICKER_H` 292, hue strip `HUE_H` 16, shade square `SHADE` 160. Match those PNGs.

## What

New in `crates/patmos-kit/`, plain data in, a response out. The kit must not know about fundos.

- **Slider row:** label, the kit `slider`, and the value as text ("16 s", "120 %"). The caller gives the
  range, linear or logarithmic, and the text. A double click goes back to the default. The value's room
  is the width of its widest text, so digits do not move the track.
- **Colour picker:** a hue strip, a shade square (saturation and value) and a hex field, for one colour.
  It keeps the hue while the colour is grey or black. A wrong hex shows the error in reserved space and
  changes nothing.

No stock egui widget. Colours come from the theme, except the ones the picker shows, which go through
`patmos_kit::color_from_rgba`. Follow "Adding a component" in
[ui-guidelines.md](../../../ui-guidelines.md).

## Done when

- The gallery shows both in every state, and the PNGs were compared with the design.
- Tests: the same rectangles in every state; both work with the keyboard and show a focus ring; labels
  for accessibility; hex → picker → hex gives the same colour; a double click resets.
- `scripts/check.sh` passes.

## Notes from implementation

Built 2026-12-24. Kit only: the design screen still draws the stand-ins until 06 and 08.

- `slider_row`: label (`SLIDER_ROW_LABEL_W` 96), kit `slider`, value text. Caller gives min, max, linear or logarithmic, default, formatted text and the widest text. Double click sets the default. Logarithmic needs min > 0.
- `colour_picker`: card, title, shade (`SHADE` 160), hue (`HUE_H` 16), hex field with a reserved error line. Hue is kept in egui memory while the colour is grey or black. Shown colours go through `color_from_rgba`. Hex accepts `#rgb` / `#rrggbb`, with or without `#`.
- Gallery page `Pickers` shows both in idle, invalid, grey and disabled (and slider-row start / middle / log / disabled). Compared with `fundo-editor-basico-*.png` and `fundo-editor-picker-*.png`.
- Choices the ticket did not decide: picker card height `COLOUR_PICKER_H` 308 (design 292 plus the reserved error line); value room is the measured width of `widest`, not `VALUE_W` 52; a grey first shown with no earlier colour uses hue 0.
- Look differences: gallery pickers sit on the gallery page, not over the editor preview; the design card had no error line (`no_help`).
- Not verified: dragging in the live gallery window; the editor view itself (still stand-ins).
