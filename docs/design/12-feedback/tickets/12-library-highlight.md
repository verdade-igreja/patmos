# 12 Bug: Músicas shows a highlighted song that is not open

Status: done
Design: owner, 2026-12-18: "when I open the music library page there's a song that's
pre-selected, but it's not really selected, it's just highlighted, so I have to click again to
display the content. Maybe because this song is added to the roteiro, so we should highlight that
in a different way."

## What

- `view/library.rs` rows (`Row.on`, `Row.live`, `lists`) and `app/library_panel.rs`. Find why a row
  is painted like the selection when the preview (`State.preview`) is not open for it. Likely the
  "in the roteiro" or "live" state shares the selected row's fill.
- Rule: exactly one look means "this is the one shown on the right": the selected fill. If the
  page opens with a remembered selection, the preview shows that song at once; otherwise no row has
  the selected look.
- "In the roteiro" gets its own quiet mark: a small `ListChecks`/run-order icon (or a 6 pt dot in
  `accent.base`) at the row's right, with the tooltip "No roteiro" (en "In the run order"); no
  fill. "Ao vivo" keeps its emphasis pill.
- Rects stay the same in every state.

## Done when

- Tests: opening Músicas with a song in the roteiro and nothing selected paints no selected row;
  a remembered selection opens its preview on the first frame; the roteiro mark is drawn for
  songs in the roteiro only.
- Look: `today-panels` songs and songs-detail, both languages; describe.
- `scripts/check.sh` passes.

## Notes from implementation

- Built by Grok, finished by Claude (Grok's weekly limit was reached mid-ticket).
- Cause: a Músicas row's `on` was `used || is_marked`, so every song already in the roteiro got the
  selected fill, while the preview on the right stayed empty. Now `on` is "this song is the one
  shown on the right" (`panel.detail`) and nothing else.
- New `Row.in_run`: on Músicas a `ListChecks` icon in `accent.base` at the row's right, tooltip
  "No roteiro" / "In the run order", no fill. Its slot is reserved on every song row, so titles
  never move. The "No roteiro" / "+1" pills are gone from Músicas (Mídia and Slides keep theirs).
- Kit: `Icon::ListChecks` (Phosphor `list-checks`).
- Tests: opening Músicas with a song in the roteiro and nothing shown paints no selected row; a
  remembered song opens its preview on the first frame with exactly one selected row; the mark is
  drawn only for songs in the roteiro; the view paint test finds no selected fill.
- Look (`today-panels` songs, both languages): Casa aberta and Mesa do meio-dia carry the blue
  checklist mark; no row looks selected while "Clique numa música para ver os slides" shows.
