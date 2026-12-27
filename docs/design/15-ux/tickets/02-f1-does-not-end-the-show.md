# 02 F1 must not end the show by accident

Status: built
Priority: P1
Size: S
Blocked by: 04
Design: none needed; words, behaviour or an existing widget

## Problem

F1 is "Help" in most programs. In Patmos it is "Reiniciar": `reset_presentation` (`app/mod.rs:2015`) takes the live item off, stops announcements and lifts the freeze, at once, with no way back. It is also the first key in the bar, always lit, next to the safe ones. A volunteer looking for help empties the wall.

## What

Decided by the owner, 2026-12-27: F1 is help.

- F1 opens the shortcuts page (ticket 30). Until that page exists, F1 does nothing.
- The reset stays a bar button without a key, called "Encerrar" ("End"). It stays at the left end, away from Anterior and Próximo, which ticket 09 puts at the right end.

"Desfazer" on the notice bar puts the same item and slide back on air (ticket 04).

## Done when

- A single F1 press never changes the output, from either window.
- After a reset, "Desfazer" brings back the item, the slide, the clear flags and the announcements.
- `scripts/check.sh` passes.

## Notes from implementation

F1 does nothing in either window. The shortcuts page is ticket 30, so no text offers help on F1. Encerrar (End) stays the left-end bar button, with no key cap. After it, the notice says "A apresentação foi encerrada" with "Desfazer", which puts the same item, slide, clear flags and announcements back on air. Ctrl/Cmd+Z does the same when Encerrar is the top of the undo stack. The Encerrar step is dropped as soon as anything new goes on air: an item, a background shown alone, or an announcement.

Existing tests that expected F1 to reset were changed: `function_keys_match_the_letter_keys` and `take_commands_reads_the_f_keys` now expect F1 to do nothing; `shortcut_labels_follow_the_clear_flags_without_moving` expects Encerrar/End and an empty key. `f1_takes_a_background_shown_alone_off_the_projector` still calls the bar reset, not F1.

Checked by test: a single F1 press from the operator window and from the output window leaves the live item and slide; after reset, Desfazer restores the item, slide, clear flags and announcements; the bar label and empty key; Encerrar, then another song on air, then Ctrl+Z leaves that song on the wall.

Not checked: a real projector, Windows, Mac, or a volunteer pressing F1 on a live Sunday.
