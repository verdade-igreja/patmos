# 01 One list of everything

Status: built and on main, 2026-12-31, except the look at the order on a real library
Blocked by: none
Design: ../notes.md

## What

No change on the screen. The data the wall needs, in one place (`app/library_panel.rs`, beside `LibraryData`):

- One list over songs, media, fundos animados (the saved ones of `backdrop_book`), decks and announcements. Each entry has its kind, name, second line, what picture stands for it, length or count, and whether it is in the open run order. "Tudo" of [15-ux/79](../../15-ux/tickets/79-search-anything.md) already joins four of them (`key_in_all`): extend that, do not add a second one.
- One search over it: `SongIndex::search` for songs, and `fold_search` for the rest. It also matches the kind's name and the colour names of `fundo_search::Colour`. Order: name starts with it, name has it, author or colour or kind, lyrics.
- Two orders: by name, and last used. Last used is the newest `events.date`, not after today, of a run order that has the item; then `announcements.last_used`; then `media.added_at`; then the name. Check on a real library that this order makes sense, and write here what was seen.
- Filters: kind, one collection, one colour.

## Done when

- Tests: each kind found by name; a song by a line of its lyrics; "azul" finds a blue image and a blue fundo animado; accents and case; both orders; a run order dated next month does not count as used; each filter with a search.
- An idle frame filters nothing (a counter in a test). One letter typed over 5,000 songs, 2,000 files and 200 fundos animados takes under 16 ms in release, measured and written here.
- `scripts/check.sh` passes.

## Notes from implementation

`app/library_items.rs` (`Entry`, `Query`, `find`), `Library::last_used` and `PatmosApp::wall_entries`.
Saved fundos animados are the ones that are not shipped models, plus favorites and the one on the projector.
Not done: the filtered-once counter comes with ticket 02; the time over 5,000 songs was not measured in
release (`one_letter_over_a_large_library`, ignored test); the order was not checked on a real library.
- 2026-12-31: measured in release with `one_letter_over_a_large_library`: 7,200 items in 0.8 ms (on a
  machine with a load of about 13), against 16 ms. An idle frame reuses the list
  (`an_idle_frame_makes_no_new_list_of_everything`). The order was still not checked on a real library.

Look, 2026-12-31 (Claude): the built library at 1920x1080 (app on a virtual screen, sample data,
pt-BR) was compared with reference/library-new-all-pt-br-1080.png. Same parts in the same places.
Differences, left as they are:
- The search box says "Buscar em toda a biblioteca", with no magnifier, and does not take the
  keyboard on opening; the reference says "Buscar em tudo: nome, um verso da letra, uma cor".
- The order's arrow is left of "Usados há pouco"; in the reference it is right of it.
