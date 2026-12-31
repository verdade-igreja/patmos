# 29 Slide previews show the real slide

Status: built
Priority: P2
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

In the song page, Nova música and the library, small slides cut lines with "…" ("O vento abre a por…") where the real slide wraps or shrinks the text. The volunteer checks something that will not happen. At 1280x680 the scrollbar also covers the edge of the third column (`song-page-pt-br-680.png`).

## What

- Draw the preview with the output's own text layout, scaled down, with the song's look. No ellipsis.
- Mark a slide whose text overflows its look with a small warning icon and a tip: "Texto demais para um slide".
- Reserve the scrollbar's width in the grid.

## Done when

- A test compares the line breaks of a preview and of the output, for long lines and several looks.
- Text is laid out again only when it changes (docs/speed.md §4).
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- The song page, "Nova música" and the library's detail draw each slide with the output's own layout (`output::paint_slide_scaled`): the same lines, the same size, scaled, with the song's model, else the run order's, at the output's size (1920x1080 without a projector). Black behind: the background is not drawn.
- A warning sign beside the caption, with the tip "Texto demais para um slide", means the output draws this text smaller than the look says.
- Real slide text is small, so the grid now has as few as two columns when narrow (it was three or four), each at least 168 points.
- The scroll bar's room is kept at the side.
