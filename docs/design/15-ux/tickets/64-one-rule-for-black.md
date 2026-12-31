# 64 Putting another item on air while the wall is black

Status: built
Priority: P2
Size: S
Blocked by: 01
Design: **owner decision first**, see the question under What

## Problem

Moving inside a song keeps Preto on. Putting another item on air lifts it without a word, because a new item starts with its flags off (`go_live`, `app/mod.rs`; `install_video_live`, `app/live_video.rs`). The same click behaves in two ways.

## What

Question for the owner: which rule?

1. **Recommended:** Preto stays until F3 is pressed again. A new item waits behind it, and the notice bar says "A tela está em preto · F3".
2. Putting an item on air always lifts Preto, and so does moving inside a song.

## Done when

- Tests for the chosen rule with a song, a deck and a video, from the computer and the phone.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- The owner's rule: black stays, only F3 lifts it. Anything put on air waits behind it, from the computer or the phone.
- The notice bar says "A tela está em preto · F3" once something was put on air while black. It goes when the black is lifted or the notice is closed. Another notice takes its place while it shows.
