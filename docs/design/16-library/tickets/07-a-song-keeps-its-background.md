# 07 A song keeps its own background

Status: being built on feat/song-background (Linux computer, started 2026-12-31)
Blocked by: 15-ux/87
Design: ../reference/library-new-all-pt-br-1080.png, ../notes.md

## What

Today a background is of the run order or of one item in it (`items.background_media`), so it is chosen again in every new run order.

- The song has a background of its own: an image, a video or a fundo animado, or none.
- Which one shows: the item's, then the song's, then the run order's (`resolve_background`). The song's is read when it goes on air and is not copied to the item.
- "Fundo desta música" on the song sets the song's. "Fundo desta música…" in the run order still sets that item's, and says "Só neste roteiro".
- The tile and the pane show the song on it. A song with none is on black, as before.
- The background deleted: the song goes back to none. Exporting a song leaves it out.
- A church that sets none sees no change.

## Done when

- Tests: the three places in order, with each one missing; changing the song's while it is on air changes the wall, and while another is on air does not; an update of an existing database; the same song in two run orders.
- 15-ux/20's tests pass unchanged.
- `scripts/check.sh` passes.

## Notes from implementation
