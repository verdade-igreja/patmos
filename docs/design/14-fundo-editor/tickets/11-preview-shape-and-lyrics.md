# 11 Preview in the projector's shape, with sample lyrics

Status: done. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 06
Suggested model: Sonnet
Design: ../reference/fundo-editor-basico-*.png (made by 04), ../notes.md

The lyrics switch sits under the preview, width `LYRICS_W` 220. The caption under it is `CAPTION_H` 22.

## What

- **Shape:** the editor's preview is fixed at 16:9 today. Draw it in the output's shape: `new_frame` in
  `app/mod.rs` already has `output_size`. With no projector it is 16:9. The preview keeps one reserved area,
  and the picture is fitted inside it, so another shape never moves the controls.
- **Sample lyrics:** a switch shows two lines of sample text over the preview, so the operator sees if the
  words can be read. Draw them with the current modelo de letra through the same slide painting the other
  previews use. Text from the catalogs; `bg-preview-sample` exists.
- The switch is off at first and is in memory only. It never touches the output or the export.
- docs/speed.md, "An unchanged slide is not shaped again": the text must not be laid out again on every
  frame of the moving background.

## Done when

- 16:9, 16:10 and 5760×1200 fit in the reserved area, and every other rectangle is the same for all three.
- With no projector the preview is 16:9. Opening or closing the projector while editing moves no control.
- The lyrics switch changes only the preview.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

Built 2026-12-24. Gustavo said to build all tickets. The PNGs are still waiting for his approval.

- The preview keeps one reserved 16:9 area. The picture is fitted inside it with `output_aspect` / `fit_aspect`, from `shared.output_size`. No projector is 16:9. Another shape never moves the other controls.
- The lyrics switch paints two catalog lines with the current modelo de letra through `output::paint_slide`, the same painting the other previews use. Font size stays cached; the LayoutJob has no time or opacity, so an unchanged sample is not shaped again on a moving-background frame.
- The switch is off at first, lives in memory, and does not change the draft or the live look. Opening the editor turns it off again.
- Tests that failed first: `the_preview_takes_the_projector_shape_inside_one_reserved_area` (16:10 stayed 16:9) and `the_lyrics_switch_changes_only_the_preview` (kit title, not the modelo). They pass after the fit and `paint_slide`. `sample_lyrics_stay_in_memory_and_leave_the_look_alone` already passed and stays as a regression. Fit at 1280×680 and 960×510, pt-BR and en, passed.
- `scripts/view-screenshots.sh fundo-editor` draws the built view. Design fixture: no projector, `Template::standard()`.

Look, `fundo-editor-basico-*.png` next to the references:

- Sample lyrics: the references draw one line of kit title (`bg-preview-sample`). The built view draws two lines in Padrão (bold, outlined). The ticket asks for two lines and the current modelo; the ticket wins.
- Speed thumb: the reference sits near the left because the draft used a linear stand-in. 16 s on a log 2–60 track sits past the middle. Ticket 06 already noted that.
- Middle lock: the design fixture has colours locked, so the reference shows a closed lock. The three locks stay unlocked. Ticket 10 owns the locks.
- Kit `slider_row` value room is the measured widest text, not the draft `VALUE_W` 52. Ticket 05 already noted that.
- BPM, beats and Tap = 1 are drawn empty. Ticket 12 owns them.
- Modelos…, Sortear and the locks are drawn and send nothing. Tickets 09 and 10 own them.
- Preview stays 16:9 on these screenshots because the design fixture has no projector.

Look, other states:

- Cores still shows today's two swatch rows, not the 16 schemes and three lights. Ticket 08. Lyrics stay off, as in the references.
- Camadas: scene picker under Add, as ticket 07 noted. Lyrics stay off.
- Export card: 5760×1200 and 1080×1920, Projetor dimmed with no projector. Ticket 13 already noted that.
- Modelos and picker PNGs are still the draft.

Choices the ticket did not decide:

- Two new catalog keys, `fundo-preview-sample` and `fundo-preview-sample-more`, split `bg-preview-sample` so Padrão keeps two lines. `bg-preview-sample` stays the one-line string the other previews use.
- Current modelo: the live item's template when something is live, otherwise `selection_template`.
- `Control::BackdropPreview` is the fitted picture, not the reserved 16:9 area.

Not verified: opening or closing a real projector while the editor is open (the layout test covers `output_size` None vs 16:9, 16:10 and 5760×1200); clicking the switch in the running operator window; a live modelo other than Padrão on the design screenshots; Gustavo's approval of the design PNGs. `scripts/check.sh` passed.
