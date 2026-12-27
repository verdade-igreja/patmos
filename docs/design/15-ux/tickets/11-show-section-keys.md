# 11 Show the 1–9 keys that jump to a section

Status: built
Priority: P2
Size: S
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-service-*.png`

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

The row is `view/centre/sections.rs`. On air a click is the key's own command; otherwise it goes to the section as a click on its slide does. Only sections with slides are listed, and names are cut, the widest first.

Differences from the reference: the buttons are a few points wider (the kit's caps). When a song has more sections than fit even with short names, the last ones are left out; they have no key anyway.

Look: `scripts/view-screenshots.sh ux-service-built`, beside `../reference/ux-service-*.png`.
