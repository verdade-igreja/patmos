# 05 Video, image and announcement cards

Status: done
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

- A video, an image and an announcement are one card at the top of the body, inset by `space::LG`. Live is a 2 px `emphasis` outline and the `song-live-tag` badge ("AO VIVO" / "LIVE"). Selected is 1 px `accent.base`. The rest are 1 px `border.subtle`. Live wins.
- The video picture is `VIDEO_THUMB_W` (320) wide, at most 45 % of the card, 16:9. A live frame is left for the caller to paint. Otherwise a still is the picture, and a film or a missing thumb is `surface.control` with the play mark. The transport sits `space::LG` to its right: Tocar and Pausar (`IconButton`, `Variant::Secondary`), restart (ghost), the clock in monospace body text, the seek track (`TRACK_H` 6, `emphasis` fill and `KNOB_R` 6 knob while on air), "Volume" (`VOLUME_LABEL_W` 64) and its track (`VOLUME_W` 160), then "Ao terminar: …" / "At the end: …" in small `text.muted`. The rows do not wrap. The whole transport is dimmed until this video is on air, and while a recording is open. Tocar is enabled only while that live video is paused, and Pausar only while it plays. The end-action buttons are gone. At 1080 the picture is taller than the rows, so the card is the picture's height. If the rows are taller than the picture, the card grows so the rows stay inside it.
- The image is its own aspect, `IMAGE_H` (360) high, less when the body is shorter, in a card with `space::MD` padding. The encaixe row and Publicar / Remover are gone.
- The announcement card is at most `NOTICE_MAX_W` (720) wide, with `space::LG` padding. The text is `TextRole::Title`, wrapped. A badge slot (`BADGE_H` + `space::SM`) stays above the text. Publicar / Parar are gone. F6 still stops it.
- A click emits `Intent::Slide`. The app runs that, and Enter on the selected card, through `on_air` with `!preview_mode`, for an image, a video or an announcement. Enter with nothing selected is not a card gesture and does not call `on_air`: it selects the card. A video goes on air from the start, as `go_live` does. An announcement is published by the card and stopped by F6. While a recording is open, `recording::pointer_allowed` refuses a gesture `on_air` turns into GoLive, and that gesture changes nothing. A click on Tocar, Pausar, restart, the seek track or the volume track belongs to the transport, not to the card.
- Look check, `scripts/view-screenshots.sh centre-built`, against `centre-video`, `centre-image` and `centre-announcement` (1080, both languages): the new PNGs match the references exactly. No differing pixels.

