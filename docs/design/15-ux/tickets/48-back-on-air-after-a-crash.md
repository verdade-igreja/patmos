# 48 After a crash, one click puts the wall back

Status: built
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

A clean close writes `clean_close` = 1 through the existing writer thread, then flushes. Start-up writes 0 the same way, so a slide change never waits on that mark. Only a stored 0 counts as an unclean close, so the first start after the update offers nothing.

When the last run did not close cleanly and a run-order song, deck, image or video was live, the notice bar names that item (and the slide, when it was one of the arrangement's) and offers "Voltar ao ar". Nothing goes on air until that click. The click puts the item on air the usual way, so a lyric corrected since the start shows as it is now, then goes to the same slide with the same Preto and clear flags. A video comes back paused. An announcement or a background shown alone is not offered, because the saved session does not hold them.

The button belongs to its own notice: another notice does not carry it. Anything put on air by the operator, the phone or the autoplay drops the offer, and so does opening another run order or removing the item, so the click never replaces what is on the wall.

After a clean close, nothing is offered. With `resume_live` on, a saved song or deck comes back at start as before, and only a video, which does not come back by itself, is offered.

Checked by test: clean close; a missing mark; crash with a song, a deck, a video and a detour; the lyric changed before the click; Preto kept; only an announcement; nothing live; the item gone at start or removed later; another notice; another item, a background or an announcement put on air first; another run order; the next video playing; `resume_live` with a video; the mark write not waiting for a held library.

Not checked: a real crash of the process or the computer, a projector, Windows, Mac.
