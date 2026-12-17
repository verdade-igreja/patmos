# 01 The built screen, the swatch row and the palettes

Status: open
Blocked by: none
Design: ../reference/plugins-fundo-changed-pt-br-1080.png, ../reference/plugins-fundo-edit-pt-br-1080.png, ../notes.md#numbers

## What

The groundwork the other tickets look against.

- **Screen `plugins-built`** (`crates/patmos/src/app/design/plugins_built.rs`): the real Emet and
  Fundo animado pages drawn with the `plugins` fixture, the same states and frames. Until a page is
  built its state may draw the draft; each later ticket moves its states over. Every ticket's look
  check uses this screen.
- **Kit widget `Swatches`** (`crates/patmos-kit/src/swatches.rs`, exported): a row of `SWATCH` (28)
  squares, `radius::SM`, gap `space::SM`, the chosen one with a `THIN` (3) `accent.base` ring
  outside, then an Outline "Outra…" button `OTHER_W` (72). Returns which swatch was clicked, or
  "other". Its rectangle never depends on the choice. Add it to the gallery. The draft's
  `swatches` in `view/settings_design.rs` is the reference.
- **Palettes** in `patmos-backdrop` (`looks.rs` or a new `palette.rs`): `FIELDS` and `LIGHTS`, seven
  colours each, as "#rrggbb" with a pt-BR and an English word per light colour (azul, turquesa,
  verde, roxo, laranja, dourado, branco). Values: the draft fixture's `fields()` and `accents()` in
  `design/plugins.rs`.
- **Recipe helpers** in `patmos-backdrop`: `with_light(color)` sets `colors[1]` and turns
  `colors[2]`, `colors[3]` by the same hue change; `with_field(color)` sets `colors[0]`.

## Done when

- Behaviour: tests that `with_light` keeps the hue distance between the accents; that `Swatches`
  has the same rectangle with any choice; that each palette has seven valid colours and words.
- Look: the gallery shows `Swatches`; `scripts/view-screenshots.sh plugins-built` renders every
  state.
- `scripts/check.sh` passes.

## Notes from implementation
