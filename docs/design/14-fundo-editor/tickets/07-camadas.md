# 07 Camadas: adjust one movement

Status: done. Gustavo said so on 2026-12-24: build all tickets.
Blocked by: 06
Suggested model: Sonnet
Design: ../reference/fundo-editor-camadas-1-*.png and fundo-editor-camadas-3-*.png (made by 04), ../notes.md

Unused movement slots stay reserved, so adding a movement does not move the sliders. On the base,
Força and Velocidade × are dimmed in place.

## What

The Camadas tab lists the movements (the base, then the overlays) and adjusts the chosen one. The data and
the shader already have all of it (`Overlay` and `Recipe` in `crates/patmos-backdrop/src/recipe.rs`).

- Pick a movement, then: strength (`amount` 0–1), zoom (0.25–4, logarithmic), variation (`seed` 0–100), hue
  (±180°), saturation (0–2), speed ×1 to ×4 (`speed`, whole numbers keep the loop seamless).
- On the base, strength and speed × are disabled, in the same place; its zoom, seed, hue and saturation are
  the recipe's own.
- Add, change and remove a movement as today, at most `MAX_MOVEMENTS` (3).
- **A movement that is added** starts from a sparse scene that suits being drawn over another. Port
  `OVERLAY_NAMES` and `overlay_scenes` from church-backdrop's
  `crates/church-backdrop-render/src/recipe.rs`. Today `State::add_movement` takes the next scene. Take the
  first one in the list that the look does not use. `ADDED_AMOUNT` stays 0.45.
- **More than 3 movements:** the data accepts 8 overlays, but today's editor shows three rows, so the
  others could not be removed. List them all; they can be removed, and adding stays off until fewer than 3
  are left.

## Done when

- Each control changes only the chosen movement. A seed above 100 is kept until its slider moves.
- A look with 5 movements loads, keeps its picture when saved unchanged, and its extra movements can be
  removed.
- Choosing another movement does not change the draft or move any rectangle.
- An added movement is one of the sparse scenes and is not already in the look.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

Built 2026-12-24. Gustavo said to build from the design screen; the PNGs are still waiting for his approval.

- Camadas lists the base, then each overlay, as kit pick buttons. Unused slots stay reserved up to `MAX_MOVEMENTS`. A look with more than three lists every movement, each extra with a remove button; Add stays dimmed until fewer than three remain. Pick one, then strength, zoom (log 0.25–4), variation, hue, saturation, speed ×1–×4. On the base, strength and speed × are dimmed in place; zoom, seed, hue and saturation write the recipe.
- Review 2026-12-24: Camadas again changes the chosen movement's scene. After Add, a reserved row uses the same previous / name list / next picker as Básico. The list is every scene (`editor.scenes`, all 82). On the base it changes the base scene. Choosing another movement does not move that row. Fit at 1280×680 and 960×510, pt-BR and en, still passed; spacing was not tightened.
- `OVERLAY_NAMES` and `overlay_scenes` are ported from church-backdrop. Add takes the first unused sparse scene; `ADDED_AMOUNT` stays 0.45.
- Tests: `overlay_scenes_are_the_sparse_scenes_in_scene_order` failed to compile before the port and passes after. `an_added_movement_is_a_sparse_scene_the_look_does_not_use`, `changing_an_overlay_scene_changes_only_that_overlay`, `camadas_scene_picker_changes_the_chosen_overlay`, `each_camadas_control_changes_only_the_chosen_movement`, `a_seed_above_100_is_kept_until_its_slider_moves`, `choosing_another_movement_does_not_change_the_draft`, `a_look_with_five_movements_loads_saves_unchanged_and_the_extras_can_be_removed`, `choosing_another_movement_does_not_move_any_rectangle`, `a_look_with_five_movements_lists_them_all_and_can_remove_the_extras`. Fit at 1280×680 and 960×510, pt-BR and en, includes the Camadas tab.
- `scripts/view-screenshots.sh fundo-editor` draws the built Camadas view with the design fixture.

Look, `fundo-editor-camadas-1-*.png` and `fundo-editor-camadas-3-*.png` next to the references:

- Scene picker: the references have no previous / name list / next under Add. The ticket asks to change a movement as today, and the review asked for Básico's picker in a reserved place. Explained.
- Middle lock: the design fixture has colours locked, so the reference shows a closed lock. This ticket draws the three locks unlocked and sends nothing. Ticket 10 owns the locks.
- Kit `slider_row` value room is the measured widest text, not the draft `VALUE_W` 52. Ticket 05 already noted that.
- Sample lyrics stay off on Camadas, as in the references. Ticket 11 owns the real sample.
- Modelos…, Sortear and the locks are drawn and send nothing. Tickets 09 and 10 own them.
- Preview stays 16:9. Ticket 11 owns the projector's shape.
- Cores still shows today's two swatch rows. Ticket 08.
- Modelos, picker and export PNGs are still the draft.

Choices the ticket did not decide: adding a movement selects it; removing one keeps the chosen index when it still exists, otherwise the last remaining; opening the editor resets the chosen movement to the base; strength double-click returns to `ADDED_AMOUNT` 0.45; the scene picker sits under Add, with `space::MD` above it and `space::LG` below, matching Básico's gap after its movement row; a seed above 100 shows that number while the thumb sits at 100.

Not verified: clicking through the running app; the projector while dragging a Camadas slider; a five-movement layout at 1280×680 (the fit fixture has two); Gustavo's approval of the design PNGs.
