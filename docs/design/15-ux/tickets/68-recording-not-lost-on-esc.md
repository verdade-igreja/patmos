# 68 Leaving a timing recording must not throw it away

Status: open
Priority: P2
Size: S
Blocked by: 04
Design: **owner decision first**, see the question under What

## Problem

Esc or "Voltar" while recording the timings of a song drops every mark at once (`cancel_recording`, `app/recording.rs`). The design of part 09 says that Esc cancels, so it may be intended, but one press loses a whole song.

## What

Question for the owner: what should Esc do?

1. **Recommended:** it still leaves at once, and the notice bar says "Gravação descartada" with "Desfazer", which brings the marks back.
2. As today.

## Done when

- Tests: leave with and without marks; undo; undo after another recording started does nothing.
- `scripts/check.sh` passes.

## Notes from implementation
