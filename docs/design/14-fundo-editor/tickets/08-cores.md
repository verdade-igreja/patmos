# 08 Cores: schemes, three lights and a real picker

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 06
Suggested model: Sonnet
Design: ../reference/fundo-editor-cores-*.png and fundo-editor-picker-*.png (made by 04), ../notes.md

The 16 schemes sit in two columns of eight, row height `SCHEME_H` 24, so Luz 3 fits at 1280×680.
"Outra…" opens the picker card over the preview. The quick panel keeps today's prompt.

## What

- **16 colour schemes:** port `PALETTES` from church-backdrop's
  `crates/church-backdrop-render/src/presets.rs` into `crates/patmos-backdrop/src/palette.rs`, with pt-BR
  and en names. One click sets the four colours and nothing else.
- **Cor do fundo** (`colors[0]`) and **Cor da luz** (`colors[1]`) keep their swatches. "Cor da luz" still
  turns the other two lights by the same hue (`with_light`).
- **Lights 2 and 3** (`colors[2]`, `colors[3]`) are new, and each changes alone.
- "Outra…" in the editor opens the kit colour picker (05) instead of asking for a code like #8a4dff. The
  quick panel keeps today's prompt, unless ticket 04 decided otherwise.
- `Slot` in `crates/patmos/src/backdrop.rs` grows to four slots.

## Done when

- A scheme changes only the four colours. The scheme in use is marked, and no scheme is marked after a
  colour changes.
- "Cor da luz" turns lights 2 and 3; changing light 2 or 3 changes nothing else.
- The picker changes the draft while dragging, never the projector.
- `palettes_are_valid_and_unique` is ported and passes.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
