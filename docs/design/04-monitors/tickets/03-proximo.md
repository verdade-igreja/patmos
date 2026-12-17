# 03 Próximo

Status: done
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

- `monitors::show_next` and `next_slot_height` replace `next_state`. Próximo is 2/3 of Programa, left-aligned, with
  a 1 px `border.subtle` and no info row. `shell::split_monitors` gives it its own height (148 at 1280×680). The
  short-window tests moved from 1280×400 to 1280×320, because the smaller Próximo now fits at 400.
- `right_column::next_monitor_caption` decides the caption from the live kind, whether it can move forward,
  whether a row is chosen, and the live title. A song without a title falls back to "Nada depois", not to
  `notice-song` (that key is an error message). The app paints it with `paint_program_status`, the same plate as
  Programa, which ellipsizes.
- The picture inside Próximo is unchanged: the open song's next row. A deck on air with an image after it shows
  no deck picture yet (today's behaviour).
- Look: song, song-end, video and idle, at 1080 and 680, in both languages, match the references. No differences.

