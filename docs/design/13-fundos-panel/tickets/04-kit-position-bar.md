# 04 Kit: position bar, expand and collapse icons

Status: done
Blocked by: 01
Suggested model: Sonnet
Design: ../notes.md (numbers from 01)

## What

New in `crates/patmos-kit/`, plain data in, a response out. It must not know about fundos.

- **Position bar:** a slim horizontal track with a thumb. Input: total steps, visible steps, first
  visible step, width, enabled. Output: the step the user asked for. The thumb's length is the visible
  share, with a minimum that stays easy to grab. Dragging and clicking the track both work; arrow
  keys move it when focused. With everything visible it is drawn disabled in the same rectangle.
- **Icons:** expand and collapse, from the bundled Phosphor font, in `icon.rs` (`Icon`, `ALL`, `glyph`,
  `name`).
- If Gustavo picked the tile-size slider in 01, do not build the bar. The drawings of `fundos-b`
  paint a slim track (`BAR_H` 16); the kit `slider` is `CONTROL` (32) tall. Then this ticket is
  the icons, and 05 uses that slim track or a kit slider that fits `BAR_H`.
- The drawings already added `Icon::ArrowsOut` and `Icon::ArrowsIn`. Finish the gallery states and
  the tests named below.

Follow "Adding a component" in [ui-guidelines.md](../../../ui-guidelines.md). Can run beside 02 and 03.

## Done when

- The gallery shows the bar in every state (start, middle, end, all visible, hover, drag, focus,
  disabled) and both icons.
- Tests: the same rectangle in every state; a focus ring and an accessibility label; dragging end to
  end reaches the first and the last step; `every_icon_is_a_distinct_glyph_the_font_draws` passes.
- `scripts/check.sh` passes.

## Notes from implementation

Built the position bar (`fundos-a`). Icons `ArrowsOut` and `ArrowsIn` were already in the kit; the gallery already lists `Icon::ALL`, and `every_icon_is_a_distinct_glyph_the_font_draws` passes.

- Widget: `position_bar` in `crates/patmos-kit/src/position_bar.rs`. Height `BAR_H` 16, track `TRACK_H` 4, thumb min `THUMB_MIN` 24, radius `SM`, as in the drawings.
- Extra input the ticket did not name: `label`, needed for the accessibility test.
- When `visible >= total` the bar draws disabled in the same rectangle, even if `enabled` is true.
- Output is the first visible step. Last reachable step is `total - visible`. Click and drag map the pointer to the thumb centre. Left and Right move one step when focused.
- Hover and drag lighten the thumb (`accent.light`). Gallery cells for hover and drag are live; a still screenshot shows them at rest. The focus cell requests focus, so the ring is in the PNG.
- Gallery screenshots: `scripts/gallery-screenshots.sh target/gallery-04`. Fields page shows every bar state; Icons page shows both arrows.
- The product view is ticket 05; this ticket does not wire the bar into `backgrounds.rs`.
