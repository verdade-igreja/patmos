# 05 Kit: slider row and colour picker

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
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
