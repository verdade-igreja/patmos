# 70 Compare the Emet lyrics with ours

Status: open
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
