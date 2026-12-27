# 16 Find a song by a line of its lyrics

Status: built
Priority: P1
Size: M
Blocked by: 18
Design: none needed; words, behaviour or an existing widget

## Problem

Search reads only the title and the artist (`filter`, `patmos-library/src/normalise.rs`). In a service people remember a line ("aquela do 'digno de louvor'"), not the title. Task 5 stops there.

## What

- The search also matches the lyrics, ignoring accents, case, punctuation and line breaks. Words may come in any order.
- Order: title starts with it, title contains it, artist, lyrics. A lyrics match shows the matching line in place of the artist, with the words in strong.
- The phone's search uses the same function.

## Done when

- Tests: accents, a phrase across two lines, the order of results, an alternative version's lyrics.
- Results within one frame (16 ms) with 5,000 songs, measured and written here.
- `scripts/check.sh` passes.

## Notes from implementation

The lyrics are read once on a worker and folded with the titles. Order: title starts with it, title contains it, artist, lyrics; the matching line stands in place of the artist with the words in strong. The phone uses the same function.

Measured in release with 5,000 songs of 24 lines: "g" 0.14 ms, "gra" 1.1 ms, "digno de louvor" 2.7 ms, "santo rio paz" 2.1 ms, no match 2.0 ms. Reading and folding the lyrics takes 157 ms on the worker, and 14 ms when nothing changed.
