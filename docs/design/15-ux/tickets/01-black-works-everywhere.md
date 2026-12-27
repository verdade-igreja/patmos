# 01 Preto (F3) works in every state

Status: open
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

principles.md says black "works in every state, from every source, including during recording". Today it does not:

- A focused text field stops every command key: `take_commands` runs only `if !text_focused` (`app/mod.rs:919`). Searching a song or fixing a lyric means F3 is dead.
- `commands_blocked` (`app/mod.rs:2108`) also stops it under a dialog, a menu, a sheet (the fundo editor) and the background player. The output window follows the same flag (`keys_blocked`).
- `enables` (`view/top_bar.rs`) turns it off while recording, and while nothing is live even if an announcement is on the screen.

## What

- F3 (not B, which is a letter) blacks out or restores in all those states, from both windows. It is consumed before any widget sees it.
- The F3 key in the bottom bar is lit whenever something is on the output, including an announcement alone.
- Black covers announcements too. Today they are painted on top of it (`app/output_frame.rs:518`), and with only an announcement on air there is no live item to hold the black, so it needs a place of its own.
- While the output is frozen (Congelar), Preto still blacks the wall at once. Today `retarget` returns early (`app/shared.rs:94`), the key lights up and the church keeps seeing the held picture. A second press gives the held picture back, still frozen.
- Lifting Preto keeps a video as it was: one paused before the black stays paused. Today `apply_black(false)` always plays it (`app/live_video.rs`).
- The other F keys keep today's rules.

## Done when

- A test presses F3 with: a focused text field, a dialog, a menu, a sheet, the background player, a recording, a frozen output, and only an announcement on air. Each one blacks the output, and a second press restores it.
- The same test from the output window.
- A paused video is still paused, and silent, after black and back.
- B typed in a text field still types "b".
- `scripts/check.sh` passes.

## Notes from implementation
