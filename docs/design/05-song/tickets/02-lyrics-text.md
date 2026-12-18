# 02 Lyrics as plain text with [Seção] lines

Status: open
Blocked by: none
Design: ../notes.md#the-song-page-page, ../session.md (answer 2)

## What

- In `patmos-core`: read and write a version's sections as one text. A line that is only
  `[Name]` starts a section; blank lines inside a section are kept as stanza breaks. Repeated
  names (`[Refrão]` twice) are one section.
- The arrangement stays a list of steps, edited only in the arrangement list; the text has no
  order line and no `## V1` codes. Importing today's songs converts them.
- Tom is no longer edited anywhere (the field stays in the data).

## Done when

- Tests: text → sections → text round-trips; today's songs convert without losing lines; an
  unknown or empty `[ ]` line is plain text.
- `scripts/check.sh` passes.

## Notes from implementation
