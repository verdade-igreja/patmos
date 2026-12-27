# 18 Músicas stays instant with thousands of songs

Status: built
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

While Músicas is open, every frame runs `filter` over the whole library (`library_data`, `app/library_panel.rs:293`). It folds accents for each title and artist, then again inside the sort key for each comparison, then builds and paints a row for every song, on screen or not. With a video playing that is every video frame. It goes against docs/speed.md §3.

## What

- Fold each title and artist once, when the library changes. Filter again only when the text or the library changes.
- Build and paint only the rows in view. The same for Slides and Mídia.
- Measure first with 5,000 songs and 2,000 media files, and write the numbers before and after here.

## Done when

- An idle frame with Músicas open does no filtering (a counter in a test).
- Typing one letter with 5,000 songs takes under 16 ms on the owner's machine, in release.
- `scripts/check.sh` passes.

## Notes from implementation

Titles and artists are folded once per change of the library, and only the rows in view are built and painted. The numbers are in ticket 16: one letter with 5,000 songs is under 3 ms.
