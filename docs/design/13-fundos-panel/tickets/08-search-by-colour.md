# 08 Search fundos by colour

Status: done 2026-12-24. Gustavo said to build all tickets.
Blocked by: 06
Suggested model: Opus for the classifier, Sonnet for the button
Design: ../reference/fundos-a-search-*.png (and the `fundos-b-` twins if Gustavo picked `b`),
../notes.md. The proposed eight colours are in `../notes.md`. The search drawings show a name
query with the Colour button unlit.

## What

Typing "azul" finds names with "azul" and pictures that are mostly blue. A colour button in the header
offers about 8 colours (the list is in `../notes.md`).

- **One classifier** for images, video thumbnails and fundo animado recipes, giving the main colours of
  each. Do not reuse `patmos_backdrop::Family`: it has 6 groups and files red under Gold.
- **Pictures:** work out the colour in the thumbnail worker (`thumb_worker` in
  `crates/patmos/src/media.rs`), from the pixels it already decoded, and send it in `ThumbDone`. `pump_thumbs`
  in `app/sidebar/media.rs` keeps it in memory next to the texture. No database change. Never on the
  window thread (docs/speed.md).
- **Videos:** the thumbnail is the first frame, so a video that changes colour can be missed.
  Accepted.
- **Animados:** from the recipe's four colours. Do not render anything.
- The colour words, pt and en, live with the matcher in `app/fundo_search.rs`. The button and a typed
  word are the same search. A name match always counts too.
- Shared with part 14: "Modelos…" (14/09) searches recipes by colour with the same classifier. If 14/09
  was built first, extend its classifier to pictures; do not write a second one.

Thumbnails arrive one per turn of the window, so on a large library the colours fill in after the
start. Until then a file is found by name only.

## Done when

- Fixtures with known colours classify right, including dark, white, grey, red and two-colour
  pictures.
- pt-BR and en colour words work in either interface language.
- A file with no thumbnail yet is found by name, and joins the colour results when its thumbnail
  arrives.
- A test or guard shows the classifier runs on the worker, not on the window thread.
- The button's rectangle is the same with and without a colour chosen.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundos` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

- One classifier in `app/fundo_search.rs` for thumbnails and recipes: eight search colours and grey.
  A colour counts from 18% of the pixels. Pictures are classified in the thumbnail worker.
- The header button offers the eight colours; a typed colour word, pt-BR or en, is the same search.
  A name match always counts.
- Grok built it. A full disk stopped its first run, and its second ended while `scripts/check.sh` was
  waiting. The orchestrator then ran `scripts/check.sh` (passed) and compared the search screenshots.
- Not checked: the open colour menu has no screenshot state; nothing was clicked in the running app.
