# 12 Typed BPM and beats per cycle

Status: done. Gustavo said so on 2026-12-24: build all tickets.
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

Built 2026-12-24. Gustavo said to build all tickets. The drawing already showed empty BPM, beats and Tap = 1; the ticket asks for the behaviour those controls did not have.

- Básico keeps `BPM_W` 64, `BEATS_W` 56 and `TAP_W` 96. The fields show the editor's typed text. Enter or leaving a field folds BPM into 50–200 and fits whole beats so the loop stays in 2–60 s. The field then shows the beats really used. The recipe still stores only `loop_seconds`.
- `clamp_bpm` and `fit_beats`, with their tests, are ported from church-backdrop `src/beat.rs`. `fit_beats` uses 2 and 60 s. One beat at 200 BPM grows to 8 beats (2.4 s), not 2.
- Moving the speed slider clears the BPM and keeps the beats. Opening another look, Novo fundo, Modelos… and Sortear clear both. Modelos… and Sortear still do not open the grid or draw a look; tickets 09 and 10 own that.
- "Tap = 1" restarts the preview cycle at phase 0 and leaves the projector. Proposed default; Gustavo has not answered. A BPM change keeps the preview phase, as the slider does (02).
- Tests that failed first: the new `backdrop` tests and `beat` tests did not compile (`type_bpm` and the rest missing). After the port and the editor state they pass: `bpm_folds_into_range`, `beats_stay_whole_and_keep_the_loop_in_range`, `typed_bpm_and_beats_set_the_loop_and_fit_beats_outside_the_slider`, `moving_the_speed_slider_clears_the_bpm`, `opening_another_look_clears_the_bpm`, `tap_puts_the_preview_at_phase_0_and_leaves_the_projector`, `saving_a_look_with_a_typed_bpm_stores_only_the_loop_seconds`. Fit at 1280×680 and 960×510, pt-BR and en. `the_editor_goes_back_saves_and_puts_live` clicks Tap, Modelos… and Sortear.
- `scripts/view-screenshots.sh fundo-editor` drew all 28 states. `scripts/check.sh` passed.

Look, `fundo-editor-basico-*.png` next to the references:

- BPM, Tempos/Beats and Tap = 1 match the references: empty fields with the em dash, same widths, Tap on the right of the row.
- Speed thumb: the reference sits near the left because the draft used a linear stand-in at 0.24. 16 s on a log 2–60 track sits past the middle. Ticket 06 already noted that.
- Middle lock: the design fixture has colours locked, so the reference shows a closed lock. The built view draws the three locks unlocked. Ticket 10 owns the locks.
- Kit `slider_row` value room is the measured widest text, not the draft `VALUE_W` 52. Ticket 05 already noted that.
- Sample lyrics are a kit title over the stand-in picture. Ticket 11 owns the real sample.
- Preview stays 16:9. Ticket 11 owns the projector's shape.

Look, other states:

- Cores still shows today's two swatch rows, not the 16 schemes and three lights. Ticket 08.
- Camadas: the references have no previous / name list / next under Add. Ticket 07 added that picker. Explained there.
- Export card is taller and draws 5760×1200 and 1080×1920; Projetor is dimmed with no projector open. Ticket 13. The BPM row behind the card still matches the Básico references.
- Modelos and picker PNGs are still the draft and match those references.

Where the ticket asks for more than the drawing: typed values change the loop, out-of-range beats are fitted and shown, the slider and opening another look clear the BPM, Tap restarts the preview, and save stores only seconds. The drawing only places the empty controls.

No control the editor had was dropped. Speed, Tap, Modelos…, Sortear, locks, save and Usar agora stay.

Choices the ticket did not decide:

- BPM and beats apply on Enter or leaving the field, so typing 120 does not jump through 1 then 12.
- Empty beats with a BPM use 4, one bar of 4/4. Clearing the BPM field also clears the beats.
- An unreadable BPM or beat count restores the last committed value.
- The slider clears the BPM and leaves the beats in the field.
- Tap always puts the preview at phase 0. church-backdrop snaps to the nearest beat when a tempo is set; the ticket says phase 0.

Not verified: typing BPM in the running operator window; Tap against live music; Gustavo's approval of the design PNGs; Gustavo's answer on Tap.
