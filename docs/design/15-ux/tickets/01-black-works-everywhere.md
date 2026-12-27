# 01 Preto (F3) works in every state

Status: built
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

F3 is taken first in both windows, even with a text field, a dialog, a menu, a sheet, the background player, or a recording. B still types in a field. With nothing live, Preto uses `idle_black` so an announcement alone can be covered and restored. While Congelar is on, Preto still paints the wall black and a second press puts the held picture back. Lifting Preto leaves a video that was paused still paused and silent.

Tests: `f3_blacks_and_restores_in_every_state`, `f3_blacks_and_restores_from_the_output_window`, `a_paused_video_stays_paused_and_silent_after_black`, `b_typed_in_a_text_field_still_types_b`. Existing tests that assumed Preto was held by Congelar, or that the bar key was off while recording or with nothing live, were updated: `a_frozen_output_publishes_nothing_for_any_command`, `the_unfreeze_applies_what_was_asked_and_a_later_ask_replaces_an_earlier_one`, `phone_commands_are_held_while_frozen_and_applied_at_the_unfreeze`, `enabled_states_follow_what_is_live_and_recording`, and the recording click on the bottom bar. `Video::volume` was added so the pause test can read silence. F1 was left alone.

Not checked: a real projector, Windows, Mac, or a volunteer at a live event. `scripts/check.sh` passed.
