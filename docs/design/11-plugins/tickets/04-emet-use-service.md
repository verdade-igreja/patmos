# 04 Emet: "Usar este culto" and the status line

Status: done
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

- One worker job: the service list, the lyrics, then the media one file at a time, sending a step
  message for each so the line reads "Baixando a mídia… 2 de 3" with the bar moving. The frame
  appends the missing songs to the run order (a locked one adds none and says so in the notice),
  then the line says "Pronto: …" with plurals. A failure midway keeps what was stored and shows
  the files that landed.
- Quiet line: "Última vez: hoje às 14:02." from the last success, kept in the library
  (`emet_last_run`).
- Tests: `lyrics_only_leaves_the_roteiro_and_a_service_appends_the_missing_songs`,
  `a_refusal_midway_says_so_and_still_shows_the_files_stored_before_it`,
  `one_of_a_repeated_song_is_added_and_a_locked_roteiro_adds_none`, `the_bar_moves_forward_through_the_steps`,
  `the_last_run_says_today_or_the_day`, and the rect checks in the connected page test.
- Look, against `plugins-built`, working, done, offline: matches after the track took
  `border.control`, as in the draft.
