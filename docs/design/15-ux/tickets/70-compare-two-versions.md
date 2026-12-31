# 70 Compare the Emet lyrics with ours

Status: built
Priority: P2
Size: M
Blocked by: 39
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

After ticket 39, a song changed on both sides keeps the Patmos text and gets a second version named "Emet". Nothing shows what is different, so someone must read both.

## What

- "Comparar", in the Emet report and in the song's "⋯", shows the two side by side with the changed lines marked.
- Each side has "Usar esta". The other stays as a version.

## Done when

- Tests: a changed word, a new section, a section in another order, two equal versions.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- The owner had said to decide and keep going, so no draft was approved first: the screenshots (`song` screen, state `compare`) are of the built page and still need the owner's look.
- "Comparar" is a page: "NO PATMOS" and "DO EMET" side by side, scrolling together, with only the differing lines filled. Below, "Usar a do Patmos" and "Usar a do Emet".
- "Usar a do Emet" swaps the texts: Emet's becomes the main version and the earlier one stays as the version "Patmos". "Usar a do Patmos" changes nothing; the "Emet" version stays.
- Entry points: "⋯" on the song page ("Comparar com a do Emet", only when there is an Emet version) and, under the Emet report, "Comparar: <música>" for up to 3 songs.
- "Voltar" from the page goes to the run order, not back to the Emet report.
- Not checked: a real Emet server.
