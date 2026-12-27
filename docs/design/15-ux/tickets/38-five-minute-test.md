# 38 Watch a volunteer use it

Status: open
Priority: P1
Size: S
Blocked by: 01, 04, 09, 10, 11, 13, 17, 20, 59
Design: none needed; words, behaviour or an existing widget

## Problem

Every ticket here comes from reading screens and code. "Hyper easy" can only be proved by someone who has never seen Patmos. principles.md already sets the test, and it has not been written down as done.

## What

Decided by the owner, 2026-12-27: the test runs after the tickets above are built, not on today's version.

The owner finds two or three volunteers. For each one:

1. Five minutes of explanation, on a 1366x768 laptop with a second screen.
2. The eight tasks of principles.md, in order, without help. Write the time, the wrong clicks and the words they say.
3. One surprise: "a banda repetiu o refrão", "tire tudo da tela agora".

Before that, Claude prepares a sample library and a one-page score sheet. Targets: Preto in under 2 s; another section in under 3 s; a song outside the run order on the wall in under 15 s; a pasted song in under 60 s. Also ask if the text is readable from their seat (the 100 % cap).

## Done when

- The results are in `docs/design/15-ux/test-results.md`, without names.
- Every miss has a ticket.
- `scripts/check.sh` passes.

## Notes from implementation

- Prepared, 2026-12-27; the test itself waits for the volunteers. `scripts/volunteer-test-library.sh <new folder>` makes the sample library (ten songs written for it, six backgrounds, a video with sound, notices, a run order for today) and the lyrics to paste. Make it again for each person. The folder can be copied to another computer.
- The score sheet is [volunteer-sheet.md](../volunteer-sheet.md), in Portuguese, one page per person.
- Opened at 1366×768 on a virtual screen: everything is there. It showed that the search covers the collection button in Fundos at that size, written in ticket 89.
