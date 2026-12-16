# 05 Video, image and announcement cards

Status: open
Blocked by: 02
Design: ../reference/centre-video-pt-br-1080.png, ../reference/centre-image-pt-br-1080.png, ../reference/centre-announcement-pt-br-1080.png, ../notes.md#each-kind

## What

In `crates/patmos/src/app/view/viewer.rs` and `view/transport.rs`; the draft is `video`,
`image` and `announcement` in `centre_design.rs`.

- **Video:** one card at the top of the body: the picture left, `VIDEO_THUMB_W` = 320 wide (at
  most 45 % of the card), 16:9, the playing frame when live; the transport right,
  `space::LG` from it:
  1. Tocar and Pausar as two `IconButton`s (`Variant::Secondary`), the one that does nothing
     now dimmed, then restart (ghost), then the clock in monospace body text.
  2. The seek track, `TRACK_H` = 6, filled `emphasis` when live, knob `KNOB_R` = 6.
  3. "Volume" (`VOLUME_LABEL_W` = 64) and its slider (`VOLUME_W` = 160).
  4. "Ao terminar: …" read only, small `text.muted`.
  The transport is dimmed while this video is not on air. Remove the end-action buttons.
- **Image:** the picture at its aspect, `IMAGE_H` = 360 high (less if the body is shorter), in a
  card, `space::MD` padding. Remove the encaixe row and Publicar / Remover.
- **Announcement:** a card at most `NOTICE_MAX_W` = 720 wide, `space::LG` padding, the text in
  `TextRole::Title` wrapped, a badge slot (`BADGE_H` + `space::SM`) always kept above it. Remove
  Publicar / Parar; F6 stops it as today.
- **Every card:** live = amber outline + badge, selected = blue, through `on_air` (ticket 02):
  a double click (or a click with the switch on, or Enter) puts it on air. A video goes on air
  from the start, as `go_live` does.

## Done when

- Behaviour: Tocar enabled only while paused and Pausar only while playing; the transport is
  disabled when the video is not live; the gesture tests for each kind through `on_air`; the
  app test that an announcement opened in the centre goes on air by the card and stops by F6.
- Fit: 1280×680 and 960×510, both languages: the transport keeps its rows; a long
  announcement wraps inside the card.
- Look: `scripts/view-screenshots.sh centre-built`; the three references match. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

