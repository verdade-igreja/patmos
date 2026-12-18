# 02 Lyrics as plain text with [Seção] lines

Status: done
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

- `patmos_core::lyrics_text` / `with_lyrics` (`crates/patmos-core/src/lyrics.rs`). A stanza break
  is stored as a `--` line, so it is also a slide break, as before.
- A section with no name is written as the UI's default name ("Seção n"), so opening a song
  converts it: the name is stored on the next save. Lines and the arrangement are unchanged.
- `with_lyrics` keeps each section's label and arrangement places by name; sections whose names
  match nothing pair up in order with the old ones left over, so a rename in place keeps its
  places. A new section goes to the end of the arrangement; a removed one leaves it.
- The old `to_text` / `from_text` (`Arranjo:` line and `## V1` codes) stay until the song page
  (ticket 03) replaces the editor that uses them. Tom leaves the UI in ticket 03.
