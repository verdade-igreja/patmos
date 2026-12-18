# 01 Biblioteca: topics as pages, and one library page

Status: done
Blocked by: none
Design: ../reference/library-*-<lang>-1080.png, ../notes.md

## What

- Topics open as centre pages (`view/shell.rs`, `view/page.rs`), the floating panel goes.
- `view/library.rs` is rewritten: header target menu, tabs, list + preview, media grid, foot.
- `view/song_detail.rs` is the inline song preview; the detail window and its state go.
- `app/library_panel.rs`: single-select songs, filter, collection, naming, hint, plain action.

## Done when

- Tests: controls inside the page in both languages; rects do not move with the choice; clicks
  become intents; Add and Enter only when something is marked and the run order is open;
  Slides has no plain action; naming a collection takes Enter.
- Look: compared with `wire-library-songs` and `wire-library-media`.
- `scripts/check.sh` passes.

## Notes from implementation

- Compared with the wireframes: same places. Differences, all on purpose: no Anúncios tab
  (part 09); the media grid is 5 across at 1920 (the wireframe's 3 across is at 1280); the
  wireframe's "Buscar título, artista ou letra" is "Buscar música ou artista" (the search does
  not read lyrics); the version switch shows every version, not two.
- The list rows were boxed at first; they are borderless now, as drawn.
- Old tests that clicked two songs to add both now add them one after the other.
