# 08 Cores: schemes, three lights and a real picker

Status: done. Gustavo said so on 2026-12-24: build all tickets.
Blocked by: 06
Suggested model: Sonnet
Design: ../reference/fundo-editor-cores-*.png and fundo-editor-picker-*.png (made by 04), ../notes.md

The 16 schemes sit in two columns of eight, row height `SCHEME_H` 24, so Luz 3 fits at 1280×680.
"Outra…" opens the picker card over the preview. The quick panel keeps today's prompt.

## What

- **16 colour schemes:** port `PALETTES` from church-backdrop's
  `crates/church-backdrop-render/src/presets.rs` into `crates/patmos-backdrop/src/palette.rs`, with pt-BR
  and en names. One click sets the four colours and nothing else.
- **Cor do fundo** (`colors[0]`) and **Cor da luz** (`colors[1]`) keep their swatches. "Cor da luz" still
  turns the other two lights by the same hue (`with_light`).
- **Lights 2 and 3** (`colors[2]`, `colors[3]`) are new, and each changes alone.
- "Outra…" in the editor opens the kit colour picker (05) instead of asking for a code like #8a4dff. The
  quick panel keeps today's prompt, unless ticket 04 decided otherwise.
- `Slot` in `crates/patmos/src/backdrop.rs` grows to four slots.

## Done when

- A scheme changes only the four colours. The scheme in use is marked, and no scheme is marked after a
  colour changes.
- "Cor da luz" turns lights 2 and 3; changing light 2 or 3 changes nothing else.
- The picker changes the draft while dragging, never the projector.
- `palettes_are_valid_and_unique` is ported and passes.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

Built 2026-12-24. Gustavo said to build from the design screen; the PNGs are still waiting for his approval.

After the disk filled, the 12 changed source files were re-read: UTF-8, matching braces, trailing newline, `cargo fmt --all -- --check` clean. No truncated ticket or view file. `scripts/check.sh` had stopped at `linking with cc failed` / `no space left on device`; that was the full disk, not a test failure. After space was freed, `scripts/check.sh` passed.

- `PALETTES` is church-backdrop's 16 schemes, with the design's pt-BR and en names (the "Envio · " prefix is dropped). One click sets the four colours only. The marked scheme is the one whose four colours are the draft's; a later colour change unmarks it.
- Cor do fundo and Cor da luz keep today's swatches. Cor da luz still uses `with_light`. Luz 2 and Luz 3 each change alone. Lights 2 and 3 reuse the light swatches.
- "Outra…" in the editor opens the kit `colour_picker` over the preview. The quick panel still asks for a code. Ticket 04 kept that prompt.
- Tests: `palettes_are_valid_and_unique` and `a_scheme_changes_only_the_four_colours` failed to compile before the port and pass after. Also `a_palette_sets_only_the_four_colours`, `lights_two_and_three_change_alone`, `a_scheme_changes_only_the_four_colours_and_is_unmarked_after_a_colour_change`, `cor_da_luz_turns_lights_two_and_three_and_those_lights_change_alone`, `the_editor_picker_changes_the_draft_and_the_quick_panel_still_asks`, `cores_shows_the_schemes_and_three_lights_and_outra_opens_the_picker`, `the_picker_drag_asks_to_change_the_draft_colour`. Fit at 1280×680 and 960×510, pt-BR and en, includes the Cores tab.
- `scripts/view-screenshots.sh fundo-editor` draws the built Cores and picker views with the design fixture. Modelos and export stay on the draft.

Look, `fundo-editor-cores-*.png` and `fundo-editor-picker-*.png` next to the references:

- Arte completa: the reference marks the first scheme. The fixture look "Raios de luz" is `#001b37`, `#d48c64`, `#ec9c6c`, `#74c4dc`, which is not a `PALETTE`. The ticket marks a scheme only when the four colours match, so none is marked. The ticket wins over the drawing.
- Middle lock: the design fixture has colours locked, so the reference shows a closed lock. This ticket draws the three locks unlocked and sends nothing. Ticket 10 owns the locks.
- Picker card: kit `COLOUR_PICKER_H` is 308 (design 292 plus the reserved error line). Ticket 05 already noted that. The hex label is Código / Hex.
- Sample lyrics stay off on Cores, as in the references. Ticket 11 owns the real sample.
- Modelos…, Sortear and the locks are drawn and send nothing. Tickets 09 and 10 own them.
- Preview stays 16:9. Ticket 11 owns the projector's shape.
- Modelos and export PNGs are still the draft.

Choices the ticket did not decide: Esc closes the picker; leaving Cores, selecting another look, discarding, closing or opening the editor also closes it; a picker drag on Cor da luz still turns lights 2 and 3; the picker title is the slot caption; English scheme names follow the design screen.

Not verified: clicking through the running app; the projector while dragging the picker; Gustavo's approval of the design PNGs.
