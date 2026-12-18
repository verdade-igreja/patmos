# 12 Bug: Músicas shows a highlighted song that is not open

Status: open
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
