# 09 Work on lyrics

Status: open
Blocked by: 03, 07
Design: ../reference/library-new-edit-song-pt-br-1080.png, ../reference/library-new-edit-song-pt-br-680.png, ../notes.md

## What

The song page (`Page::Song`, `view/song_page.rs`) in the frame of ticket 08: a large slide and the slides under it on the left; name, lyrics and background in the pane.

- The editor, its rules and what it saves do not change; only where its parts stand. Author, versions, the split and the arrangement stay on it. The draft leaves them out: draw the full pane first, at both sizes, and show it to the owner before building.
- A click on a slide puts the cursor on its lines, and the cursor in the lyrics chooses the slide.
- "Trocar…" opens the wall narrowed to what can be a background, to choose one or go back (Esc).
- Do it after [15-ux/52](../../15-ux/tickets/52-one-song-editor.md), or together with it, so the arrangement moves once.

## Done when

- Every test of the song page passes.
- Tests: slide and cursor follow each other; "Trocar…" and Esc; text being typed is not lost when leaving.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

2027-01-01: the drawing (2026-12-30) was compared with the song page of main (4dd6abe). The layout is not built, so the drawing still stands as a direction, but it is behind the page:
- Since 15-ux/52 and the hidden arrangement, the page is lyrics box left, slide grid, split row, version pills on top, "Pronto" at the foot. "Arrangement stays on it" above is out of date.
- The drawing lacks "Desfazer", the versions and the split row. It has what the page lacks: a large preview, the name as a field and the song's background with "Trocar…".
- Redraw with these before asking the owner.

