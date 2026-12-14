# 04 Fundos strip

Status: done
Blocked by: 01
Design: ../reference/shell-live-pt-br-1080.png, ../reference/shell-live-en-680.png, ../notes.md#fundos-strip

## What

The backgrounds panel (`crates/patmos/src/app/view/backgrounds.rs`) redrawn as a strip in the
new `Regions::fundos`.

- Fill `surface.panel`, a 1 px `border.subtle` line on top, `space::MD` padding.
- Header row, `size::CONTROL` tall, left to right, `space::SM` apart:
  - ghost `IconButton` `Icon::CaretDown`, `Size::Sm`, folds the strip (see below);
  - the label "Fundos" / "Backgrounds", strong body;
  - the playlist as a `Button` with `Icon::CaretDown`, `Size::Sm`, opening today's playlist
    choice;
  - a `segmented` Imagens / Vídeos;
  - right-aligned, a `segmented` Preencher / Ajustar / Esticar / Original, as wide as the room
    left minus `space::XL`, at most 360 (`FIT_MAX`).
  - Widths of label / playlist / kind: 120 / 160 / 200 when the strip is at least 1000 wide
    (`FUNDOS_WIDE`), else 104 / 96 / 136.
- Tiles: one row under the header, `space::SM` below it. Each picture is 16:9, as tall as the
  row minus `size::CAPTION_H`, `space::SM` apart, with its name under it in small text,
  `text.soft`. The chosen one has a 2 px `theme.emphasis` outline and its name in
  `theme.emphasis`. Click, double-click, video loop mark and hover preview behave as in today's
  grid. More tiles than fit scroll sideways with the wheel. The scroll bar must not change the
  strip's rectangle.
- Folded: the strip is the header row plus padding, and the centre grows by the difference.
  Stored as a `ui_*` key like the other regions. **Open** in the notes; build it and write the
  height you used below.
- Replaces the two-column grid and its footer (`BG_COLUMNS`, `BG_FOOTER_H`, `BG_BUTTON_W`).
  Delete what is left unused.
- The draft: `fundos_strip` in `shell_design.rs`. Its gradients stand in for the pictures.

## Done when

- Behaviour: tests for the header widths at both sides of 1000, for the tile count at the two
  reference sizes (6 at 1920, 3 at 1280), and that the strip's rectangle is the same with a
  chosen background or none, and with a hover preview (Still rule).
- Fit: "Backgrounds" and both segmented controls fit without truncation at 1280×680 in English.
- Look: the strip in the four reference PNGs matches, apart from the pictures. List every
  difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- Folded height: 48 at scale 1 (`space::MD` × 2 + `size::CONTROL`). Stored as `ui_fundos`, default open.
- Look: none. The fundos strip in all four frames matches the reference PNGs, pictures included.
- The fold button is `CaretDown` while the row is open and `CaretRight` when the strip is only the header.
- Publish and unpublish stay on the context menu and on double-click. The footer buttons are gone.
