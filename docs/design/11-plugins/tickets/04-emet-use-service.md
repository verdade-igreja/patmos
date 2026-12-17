# 04 Emet: "Usar este culto" and the status line

Status: open
Blocked by: 03
Design: ../reference/plugins-emet-<lang>-<h>.png, ../reference/plugins-emet-working-<lang>-<h>.png, ../reference/plugins-emet-done-<lang>-<h>.png, ../reference/plugins-emet-offline-<lang>-<h>.png, ../notes.md#the-status-line

## What

Draft: the bar in `emet_connected` and `status_line` in `view/settings_design.rs`.

- **The bar**, right under the list (`space::MD`), `BAR_H` + `STATUS_H`: the status line, then the
  hint left, Outline **Só as letras** (`CONNECT_W` 160) and blue **Usar este culto** (200) right,
  `space::MD` apart. Both disabled while working; "Usar este culto" also with nothing chosen.
- **Usar este culto** runs lyrics, then media, then the run order as one job in `app/emet.rs`,
  reporting its step and a fraction. It replaces `emet-download`, `emet-media` and `emet-apply` as
  three buttons. **Só as letras** is today's lyrics job.
- **Status line** kinds: quiet (muted), working (step text and a `THIN` 3 progress bar,
  `surface.control` track, `accent.base` fill), done (CheckCircle `status.good` and the counts),
  failed (Warning `tones.danger.fill` and the text in primary). Rewrite every failure string so it
  ends with what to do (the list is in the notes). After a success the quiet line says when it last
  ran, kept in the library.

## Done when

- Behaviour: tests that one "Usar este culto" brings lyrics, media and the run order and reports
  each step; that a failure midway says so and keeps what was stored; that the bar's buttons stay
  where they are in every state.
- Fit: 1280×680 and 960×510, both languages; the longest failure fits the line or ellipsizes.
- Look: the four references against `plugins-built`. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation
