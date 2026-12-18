# 01 Próximo goes from the right column

Status: done
Design: owner, 2026-12-18: "when we are displaying the lyrics we don't need another Próximo
display. We already have the preview on the top, which is enough."

## What

- Undo ticket 04-monitors/06 (merge 5b1cb49): the right column is Programa, then the live song
  rows (`view/live_rows.rs`) taking all the room under it, as after commit 9b99f67.
- Remove the Próximo slot from `view/shell.rs` regions, `right_column.rs` (`show_next`,
  `next_slot_height`, `next_monitor_caption`), `paint_next_picture` in `app/mod.rs`, the
  `monitor-next-*` i18n keys in both catalogs if nothing else uses them, and the design screens'
  Próximo (`design/monitors_built.rs`, `monitors_today.rs`, `main_screen.rs`, `centre_today.rs`).
- The "Ver" menu keeps working; if it has an entry only for Próximo, it goes.
- Still rule: slot rects do not depend on what is live.

## Done when

- Tests: the shell split gives Programa then the rows at 1280×680 and 1920×1080; no Próximo rect.
  Old Próximo tests are removed, not left failing.
- Look: `scripts/view-screenshots.sh main` and `today-panels`: the right column shows Programa,
  "Fundo: …", the song rows. Write what you saw under Notes.
- `scripts/check.sh` passes.

## Notes from implementation

- Undid ticket 04/06: the right column is Programa, then the live rows from its bottom to the
  column's bottom, as after 9b99f67. `Regions` has no Próximo rect. At 1280×680 the rows are
  304×378 starting at y=270; at 1920×1080 (scale 1.5) they fill the rest of the column the same way.
  Short windows (1280×480 and 1280×320) keep the rows too.
- Removed `show_next`, `next_slot_height`, `next_monitor_caption`, `paint_next_picture` and the
  `monitor-next-end` / `monitor-next-nothing-after` strings. `monitor-next` stays: the part 04
  draft (`design/monitors.rs`) still names the old Próximo picture. The Ver menu has no
  Próximo-only entry, so it is unchanged (Roteiro, Ao vivo, Prévia, Projeção).
- The design harness still does not paint the monitor picture, so Programa is an empty frame in
  `main` and `today-panels`. The rows under it are the live song.
- Look, `main` at scale 1 and 0.75, both languages: live shows Programa, "Fundo: Cruz" /
  "Background: Cross", then "Grande é o Senhor" / "Great is the Lord" with Verso 1, the live
  Verso 1 and Refrão. Nothing open shows Programa and an empty column under it, no Próximo.
  `today-panels` (songs-detail, announcements, output, both languages) shows the same column:
  Programa, the background line, and the three song rows filling the rest. The old
  `proximo-back` references still show the Próximo picture between them.
- `scripts/check.sh` passed (fmt, clippy, 856 tests, design clippy and tests).
  `cargo +1.100 clippy -q --workspace --all-targets --all-features -- -D warnings` passed.
