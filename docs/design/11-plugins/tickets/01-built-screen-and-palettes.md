# 01 The built screen, the swatch row and the palettes

Status: done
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

- `plugins-built` (`design/plugins_built.rs`) draws the real Fundo animado page for every
  `fundo-*` state; the `emet-*` states still draw the draft until tickets 02 to 04.
  `today-panels` now draws the same built page for its two Plugins states.
- `patmos_kit::Swatches` (`swatches.rs`) is in the gallery ("Cores"). Its gap is `space::MD`, as
  in the draft and the references, not `space::SM` as this ticket said. The chosen ring is
  `accent.base`, `FOCUS_RING` wide, `SWATCH_RING` (3) outside the swatch.
- Palettes: `patmos-backdrop/src/palette.rs` (`FIELDS`, `LIGHTS`, words in both languages,
  `nearest_light` for a colour typed under "Outra…"); `Recipe::with_field` / `with_light`.
- Tile stills: `patmos_backdrop::Stills` renders a 320×180 frame on its own device, on a thread
  (`backdrop::Stills`); the tile shows the gradient stand-in until it arrives. An ignored test
  (`cargo test -p patmos-backdrop -- --ignored a_still`) renders one on a real GPU.
