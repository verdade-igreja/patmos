# 11 Show the 1–9 keys that jump to a section

Status: open
Priority: P2
Size: S
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Keys 1 to 9 jump to a section (`app/keys.rs`), but no screen says so. They follow the order of the song's sections, so 2 can be "Refrão" while a card reads "Verso 2". A singer who repeats the chorus is the most common surprise in a service.

## What

- A row of small section buttons over the slide grid: key cap and name ("1 Verso 1", "2 Refrão", "3 Ponte"). A click does what the key does. The current section is marked.
- Sections past 9 have no cap. A song with one section keeps the empty row, so nothing moves.

## Done when

- Tests: a click equals the key, for a section ahead and for one already passed.
- The longest names are cut with "…", in both languages, at both sizes.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
