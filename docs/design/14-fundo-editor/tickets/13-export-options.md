# 13 Export options

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 02, 04
Suggested model: Sonnet
Design: ../reference/fundo-editor-export-*.png (made by 04), ../notes.md

The card is `EXPORT_CARD_W` 400 × `EXPORT_CARD_H` 268. It draws four sizes: Full HD, 4K, HD,
Projetor. 5760×1200 and portrait were not drawn; that stays open in `../notes.md`. Frames per
second: 24, 30, 60. Format: H.264, ProRes.

## What

Today `export_video` in `crates/patmos-backdrop/src/export.rs` always writes 1920×1080, 24 fps, H.264
(`WIDTH`, `HEIGHT`, `FPS`). "Exportar vídeo…" gets options before the file dialog:

- **Size:** Full HD, 4K (3840×2160), HD (1280×720), 5760×1200, portrait (1080×1920), and "Tamanho do
  projetor" when one is open. No free size. Both sides must be even for H.264: round the projector's
  size down.
- **Frames per second:** 24, 30, 60.
- **Format:** H.264 (.mp4) or ProRes (.mov). ProRes flags from `codec_args` in church-backdrop's
  `src/export.rs` (`prores_ks`, profile 3, `yuv422p10le`). No HAP. H.264 keeps Patmos's `veryfast`, CRF 18.
- **"Mostrar na pasta"** after it ends: `show_in_folder` in `crates/patmos/src/reveal.rs`.
- Save the choices as an app setting, never in the recipe: that would change the fingerprints.
- `export_file_name` always ends in `.mp4`; it must follow the format. So must the file dialog's filter
  (`DialogRequest::ExportBackdrop` in `app/file_dialog.rs`).
- The export keeps its own GPU device and thread, as now. It must not slow the projector.
- The tile menu's "Exportar vídeo…" uses the same options.

Does not need the tabs: it can be built any time after 02 and 04. If 06 is not done, the options open from
today's button.

## Done when

- With the default choices, the ffmpeg arguments are the same as today's (test the argument list).
- The extension follows the format, also when the user typed another one in the dialog.
- A size larger than the GPU can render ends in a notice, not a crash.
- The choices survive a restart, and a look's fingerprint does not change with them.
- One real export in each format opens in a video player, checked by hand and written below.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
