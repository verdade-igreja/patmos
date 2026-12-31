# 07 A song keeps its own background

Status: built, 2026-12-31, except the picture on the tile and in the pane (tickets 02 and 03)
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

- Stored on the song (`songs.background_media`, `songs.background_look`, `Library::set_song_background`).
  `forget_backgrounds`, which drops the run orders' backgrounds at each start, leaves it.
- `PatmosApp::own_background_of(item)` is the one place that says what an item has of its own: the
  item's, else its song's. The wall, the Fundos marks and the ready check use it.
- Set from the song's right-click menu in the library, "Fundo desta música…" (the next tile in Fundos),
  and removed with "Sem fundo desta música". The run order's entry now reads "Fundo só neste roteiro…".
- **For tickets 02 and 03:** draw the song's tile and pane on `song_backgrounds`, and give the pane
  "Trocar…" through `choose_library_song_background`.
- While the open song wears its own (the item's or the song's), a click on a tile in Fundos is for that
  item in that run order. "Usar o do roteiro" removes the item's only; the song's then shows.
- Changing the song's background is not a Ctrl/Cmd+Z step, except after the search used a fundo.
- One assertion of the earlier tests changed with the type of `bg_choosing`; what they check did not.
- Tests of `patmos` and `patmos-library`, clippy and format were run, not the whole `scripts/check.sh`.

- 2026-12-31: a song with an image of its own is drawn over it on the wall and, on "Tudo", in the
  panel. Still to do: a video's or a fundo animado's picture (both stay black), the panel's preview on
  Letras, and "Trocar…" in the panel.
- 2026-12-31: the panel has "Fundo desta música…" for the chosen song. Removing it is still only in
  the right-click menu.
