# 13 Export options

Status: done. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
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

Built 2026-12-24. Gustavo said to build all tickets. Review the same day: the ticket text wins over the drawing where the drawing left something out.

- "Exportar vídeo…" (editor button and tile menu) opens a 400×300 card: Full HD, 4K, HD, 5760×1200, 1080×1920, Projetor; 24 / 30 / 60; H.264 / ProRes. The six sizes sit in two rows of the size control. "Exportar…" then opens the file dialog. The encode stays on its own GPU and thread.
- Projetor stays on the card. With no projector open it is dimmed in place and not clickable. A saved Projetor choice then shows Full HD and exports 1920×1080, and the saved setting stays Projetor.
- After a successful export the notice bar says the export finished and offers "Mostrar na pasta". The folder opens only when that button is clicked. The same notice covers a tile-menu export.
- Choices live in the app setting `backdrop_export`, never in the recipe. Default ffmpeg arguments match today's list. The file name and the dialog filter follow the format; a typed extension is replaced. A size past `max_texture_dimension_2d` ends in `plugins-export-too-large`.
- Tests that failed first: `default_choices_keep_todays_ffmpeg_arguments` (API missing), then the app tests for the card, file name and saved choices. Review tests: `the_card_offers_every_named_size`, `a_saved_projector_size_falls_back_without_rewriting_the_setting`, `projetor_is_dimmed_when_no_projector_is_open`, `a_finished_export_waits_to_be_shown_in_the_folder`, `a_finished_export_offers_the_folder_and_does_not_open_it`. They pass after the engine, the card and the notice action.
- Hand check: H.264 `look.mp4` (1920×1080, 24 fps, yuv420p) and ProRes `look.mov` (`prores_ks` HQ, yuv422p10le) both opened in mpv.

Look, `fundo-editor-export-*.png` next to the references:

- The card is taller (400×300) and draws two size rows: Full HD / 4K / HD, then 5760×1200 / 1080×1920 / Projetor. The ticket asks for those sizes; the drawing left them out.
- The design fixture has no projector open, so Projetor is dimmed. The references draw it live.
- Size is a two-row choice grid, not one segmented row. Frames per second and format stay segmented.
- At 1280×680 the taller card covers more of the right column than the 268-high reference card. The fit test still passes at 1280×680 and 960×510 in pt-BR and en.
- Right column: speed thumb, lock icons and kit slider value room differ from the draft references, the same as `fundo-editor-basico-*.png` on this branch. Tickets 05, 06 and 10 already noted those.

Choices the ticket did not decide:

- Size labels for the extra sizes are the pixel counts `5760×1200` and `1080×1920`.
- Cancelling the file dialog leaves the options card open.

Not verified: a live export from the running operator window (the GPU tests wrote the files); the projector's frame rate during an export; Gustavo's approval of the design PNGs.
