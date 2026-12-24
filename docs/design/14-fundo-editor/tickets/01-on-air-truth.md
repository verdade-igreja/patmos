# 01 On-air truth and saved-look safety

Status: done. Gustavo said so on 2026-12-24: build all tickets.
Blocked by: none, except Gustavo's go
Suggested model: Opus
Design: none (no visual change)

## What

Two problems found by reading `crates/patmos-backdrop/src/book.rs`. **Neither was seen in the app.
Reproduce first:** write the failing tests, and stop and report if one does not fail.

**A. Saving over the fundo that is on air.** `Book::overwrite` changes the entry but not `live`.
`live_id()` finds the live entry by `fingerprint`, so it should return `None` afterwards. Expected
effects: the page says "Desligado" (`fundo-off`) while the fundo still shows, no tile is marked live, and
`remove` lets the look be deleted.

- `Book` keeps the live entry's id, with a serde default so old books load. An old book without it falls
  back to the fingerprint once, on load. `put_live` sets it. `live_id()` and `remove` use it.
- The projector keeps the old picture after Salvar, until "Usar agora". So the entry and `live` can
  differ: `State::live_and_unchanged` in `crates/patmos/src/backdrop.rs` must compare the pictures too, or
  "Usar agora" in the quick panel is disabled just when it is needed.

**B. Saved looks that Salvar refuses.** `is_stock` is `1..=LOOKS.len()`. `LOOKS` had 6 looks from v0.9.0
to v0.10.2 and has 8 since v0.10.3, so in a book from before, the user's own entries 7 and 8 count as stock.
Those books also never get the two new looks.

- An entry is stock when its picture is one of `LOOKS` (by fingerprint), not by its id.
- The book remembers which `LOOKS` ids it was given. On load, a missing one is added once, with a fresh
  id. One the user deleted does not come back.
- A book without that record: treat the six original looks as given; add `aurora-stars` and `dawn` when no
  entry has their picture. Known limit: someone who deleted those two on v0.10.3 or later gets them back
  once.

## Done when

- Salvar on the live look keeps the status line, the live tile and the editor's caption right, and
  `Book::live()` is unchanged. "Usar agora" is then enabled and puts the new version on air.
- That look cannot be deleted, in the strip and on the page.
- A stored six-look book (JSON in the test) with the user's entries 7 and 8 loads, and both can be
  overwritten. Stock looks still cannot.
- That book gains the two missing looks once. A stock look deleted afterwards stays deleted after
  another load.
- A book saved by today's version loads with the same live look, names and favourites.
- `scripts/check.sh` passes.

## Notes from implementation

Reproduced first. These failed on the old code:

- After Salvar on the live look, `live_id()` was `None` (book and `State`).
- A six-look JSON book treated entries 7 and 8 as stock (`is_stock` / `can_overwrite`).
- That book did not gain `aurora-stars` or `dawn`.

The predicted "`Usar agora` disabled after Salvar" did **not** fail on the old code: `live_id()` was already `None`, so `live_and_unchanged` was false. After the book keeps the live entry id, that comparison would have gone true while the projector still had the old picture, so `live_and_unchanged` now also compares the pictures.

Choices the ticket left open:

- Stored fields are `live_entry` (`Option<u64>`) and `given_looks` (`Vec` of `LOOKS` ids).
- The six original looks are the ids `aurora`, `clouds`, `rays`, `mesh`, `silk`, `embers`.
- On load, a look missing from `given_looks` is added only when no entry already has that picture, so a user's copy is not duplicated.
- `repaired` restores given looks before the live entry id, so a live picture that matches a newly added look can be found.

Not verified in the running app: the status line, tiles and editor caption were checked through `State` (`live_name`, `tiles` / `all_tiles`, `selected_name`). `scripts/check.sh` passed.
