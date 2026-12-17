# 03 Próximo

Status: open
Blocked by: 01
Design: ../reference/monitors-song-pt-br-1080.png, ../reference/monitors-song-end-pt-br-1080.png, ../reference/monitors-video-pt-br-1080.png, ../reference/monitors-idle-pt-br-1080.png, the same at 680, ../notes.md#próximo

## What

Draft: the end of `column` in `view/monitors_design.rs`. Real view: `view/monitors.rs`,
`view/shell.rs` (the next slot), `app/mod.rs` (`paint_next_picture`).

- `space::LG` under the info row: the heading "Próximo" (`HEADING_H` = 22), strong body
  `text.soft`; `space::SM`; the picture `NEXT_RATIO` = 2/3 of Programa's width, 16:9,
  left-aligned, 1 px `border.subtle` outside. No info row. `next_state` goes.
- When it shows nothing, a caption in the picture (today's centred caption on the scrim):
  - nothing on air and nothing chosen: `nothing-live`;
  - the live item has nothing after it (a video, an image, an announcement, the last image of a
    deck without repeat): "Nada depois" / "Nothing after";
  - the last slide of a song is live: "Fim de <título>" / "End of <title>" (the song's title).
  New i18n keys for the last two.
- The column under Próximo stays empty (no new region). If the column is too short for Próximo,
  it is left out, as today.

## Done when

- Behaviour: tests for the three captions (which state gives which), and that Próximo's width is
  2/3 of Programa's.
- Fit: 1280×680 and 960×510, both languages: "Fim de <a long title>" ellipsizes inside the picture.
- Look: `scripts/view-screenshots.sh monitors-built`; Próximo in the four references above,
  1080 and 680, both languages. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

