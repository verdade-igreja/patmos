# 48 After a crash, one click puts the wall back

Status: open
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

If Patmos or the computer stops in the middle of a service, the app opens with nothing on air. Returning to what was live is a setting in Telas, off by default (`resume_live`, `app/mod.rs:583`), and with it off the app says nothing about what was on. The volunteer must find the item and the slide again while the church waits.

## What

- Patmos marks a clean close. When the last run did not close cleanly and something was live, the notice bar says "O Patmos fechou sem querer. Estava no ar: Grande é o Senhor, slide 2" with "Voltar ao ar".
- The click restores the item, the slide and the background. A video comes back paused. Nothing goes on air without the click.
- Only run-order items come back. The saved session holds no announcement and no background shown alone, so with only those on air nothing is offered.
- After a clean close, nothing is offered. The setting keeps working as today.

## Done when

- Tests: clean close, crash with a song, a deck, a video, only an announcement and nothing live; the item no longer exists.
- The mark is written without slowing a slide change.
- `scripts/check.sh` passes.

## Notes from implementation
