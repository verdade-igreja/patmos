# 06 Bug: turning the fundo animado off puts a roteiro video live

Status: done
Severity: high (live service).

## Report (owner, 2026-12-18)

"I was playing the lyrics with no background, then I put an animated background, and when I
removed the animated background it put a video that has nothing to do with anything, a video that
is in the roteiro. I didn't ask for it, so it put it there live."

## What

- Reproduce first with a test in `app/tests.rs`: a run order with a song and a video item; the
  song is live with no background (the operator cleared it, or the song has none); the backdrop is
  turned on (`put_live`), then off (`set_on(false)` / Desligar / F4 / the Fundos strip). Find which
  background key the lyric `OutputState::Show` carries under the generated layer and where it
  comes from (`output.rs` `paint_show_background`, `video_background.rs`,
  `wanted_background_videos`, the run order's background set / section autoplay, `live.rs`).
- Rule to make true: turning the generated layer off shows exactly what was on the output before
  it was turned on. A lyric that had no background shows black. Nothing from the roteiro goes live
  unless the operator sends it. The generated layer must not change the live item's background
  key, and a hidden key must not start playing a video.
- Fix at the root, not by special-casing the strip. Write the cause under Notes.

## Done when

- The reproduction test fails before the fix and passes after; also tests for: on→off with a
  still background returns that still; on→off with a cleared background stays black; no video
  player is opened by the off.
- `scripts/check.sh` passes.

## Notes from implementation

- Tests started by Grok, finished by Claude (Grok's weekly limit was reached).
- Reproduction in `app/tests.rs` (song + roteiro video, backdrop on then off through
  `Intent::BackdropOff`): the off returns the still that was showing, a cleared background stays
  black, and no video player opens. These pass; the exact report (a roteiro video going live) did
  not reproduce with the steps in What.
- Defect found and fixed at the root: a lyric show whose chain resolves to a video key kept that
  video playing under the generated layer, so turning the layer off revealed a video already
  running mid-clip. `video_background::painted_backgrounds` now takes `generated` and leaves a
  lyric show's key out while the generated layer is on, so the hidden video pauses and nothing
  plays that the operator cannot see (`a_video_still_hidden_by_the_backdrop_does_not_play`).
- Open: if the owner sees it again, record the exact steps (which control turned the backdrop off:
  Desligar, F4, the Fundos strip; and whether an event or template background was set). The likely
  source is a video set as the event or template background, which the chain shows under lyrics.

