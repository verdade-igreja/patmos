# 01 Próximo goes from the right column

Status: open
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
