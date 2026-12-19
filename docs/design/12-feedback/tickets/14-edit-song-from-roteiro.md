# 14 Edit a song from the Roteiro; hide "Editar arranjo"

Status: done
Design: owner, 2026-12-18: "I'm not finding a way to edit this song after it was added to the
Roteiro. There's an option to change the arranjo but it is not a feature for now, could be
hidden."

## What

- The Roteiro song row menu (`entries` in `crates/patmos/src/app/view/run_order.rs`, the same
  menu from "⋯" and from a right click) gets **"Editar música"** (`edit-song`, already in both
  .ftl files) in the place where "Editar arranjo" is now.
- Choosing it opens the song editor on **the version that roteiro item uses**
  (`EditorRequest::Edit(version)`, the same editor the Biblioteca's "Editar música" opens via
  `library_panel.rs` `Intent::Edit`). Add a `MenuAction::EditSong` / `RunIntent::EditSong(id)`
  and handle it in `run_column.rs`. If the item's song or version is gone, do nothing.
- After saving, the roteiro item shows the edited text (it reads the song from the library; check
  that a live/selected item refreshes like after a Biblioteca edit).
- **Hide "Editar arranjo"** from that menu. Keep the arrangement code (`Action::EditArrangement`,
  `arrangement_sheet.rs`, the page) in place, only unreachable from the menu, so it can come back
  later. Do not delete the `edit-arrangement` strings. No other screen shows it today; leave the
  song page's arrangement list as it is.
- Works in both Montar and Rodar menus.

## Done when

- Tests: a song row's menu has "Editar música" and no "Editar arranjo"; choosing it asks the
  editor for that item's version (pick a roteiro item that uses a non-first version); update the
  run_order menu tests that listed `EditArrangement`.
- Look: screenshot of the roteiro with the row menu open, if the harness has one
  (`scripts/view-screenshots.sh`); describe under Notes.
- `scripts/check.sh` passes.

## Notes from implementation

- Started by Grok (stopped at its weekly limit), finished by Claude.
- The Roteiro song row menu has "Editar música" (`MenuAction::EditSong` → `RunIntent::EditSong`)
  where "Editar arranjo" was; `edit_run_song` (app/run_column.rs) opens the editor on the item's
  own version (the first version when the item names none). A missing item/version does nothing.
- "Editar arranjo" is off the menu; `MenuAction::EditArrangement`, `Intent::EditArrangement`, the
  sheet and the strings stay for later.
- Tests: `a_song_row_menu_edits_the_song_and_hides_the_arrangement`,
  `editing_a_song_from_the_roteiro_opens_the_version_the_item_uses` (edits a non-first version and
  checks the selected and live item follow the save); the menu tests list `EditSong`.
- No screenshot: the harness has no open row menu.
