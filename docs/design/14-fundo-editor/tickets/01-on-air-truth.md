# 01 On-air truth and saved-look safety

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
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
