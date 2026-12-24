# 12 Typed BPM and beats per cycle

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 06
Suggested model: Sonnet
Design: ../reference/fundo-editor-basico-*.png (made by 04), ../notes.md

BPM (`BPM_W` 64), beats (`BEATS_W` 56) and "Tap = 1" (`TAP_W` 96) sit on the speed row of Básico.
The design uses the proposed default: "Tap = 1" restarts the preview only. Gustavo has not answered.

## What

Next to speed: a BPM field and beats per cycle. They set the loop: beats × 60 ÷ BPM seconds.

- Port `clamp_bpm` (50–200, doubling or halving to get there) and `fit_beats`, with their tests, from
  church-backdrop's `src/beat.rs`. Limits for `fit_beats`: 2 and 60 s, the speed slider's.
- The recipe keeps only `loop_seconds`. BPM and beats are the editor's state, not saved: a new field in
  the recipe would change every fingerprint.
- Moving the speed slider clears the BPM. Opening another look, Modelos and Sortear clear it too.
- **"Tap = 1"** restarts the preview's cycle at that moment, to line it up with the music. Preview only,
  unless ticket 04 decided otherwise. "Usar agora" keeps the projector's own phase (02).
- The change is smooth, as with the slider (02).
- No microphone and no audio dependency: that is ticket 14, deferred.

## Done when

- 120 BPM with 4 beats gives 2 s. A combination outside 2–60 s has its beats fitted, and the field shows
  the beats really used.
- Moving the speed slider clears the BPM.
- "Tap = 1" puts the preview at phase 0 and leaves the projector alone.
- Saving a look with a typed BPM stores only the loop's seconds.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
