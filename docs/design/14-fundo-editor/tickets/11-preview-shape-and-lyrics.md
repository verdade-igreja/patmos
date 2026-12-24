# 11 Preview in the projector's shape, with sample lyrics

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 06
Suggested model: Sonnet
Design: ../reference/fundo-editor-basico-*.png (made by 04), ../notes.md

The lyrics switch sits under the preview, width `LYRICS_W` 220. The caption under it is `CAPTION_H` 22.

## What

- **Shape:** the editor's preview is fixed at 16:9 today. Draw it in the output's shape: `new_frame` in
  `app/mod.rs` already has `output_size`. With no projector it is 16:9. The preview keeps one reserved area,
  and the picture is fitted inside it, so another shape never moves the controls.
- **Sample lyrics:** a switch shows two lines of sample text over the preview, so the operator sees if the
  words can be read. Draw them with the current modelo de letra through the same slide painting the other
  previews use. Text from the catalogs; `bg-preview-sample` exists.
- The switch is off at first and is in memory only. It never touches the output or the export.
- docs/speed.md, "An unchanged slide is not shaped again": the text must not be laid out again on every
  frame of the moving background.

## Done when

- 16:9, 16:10 and 5760×1200 fit in the reserved area, and every other rectangle is the same for all three.
- With no projector the preview is 16:9. Opening or closing the projector while editing moves no control.
- The lyrics switch changes only the preview.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
