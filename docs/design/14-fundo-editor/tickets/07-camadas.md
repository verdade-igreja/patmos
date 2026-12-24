# 07 Camadas: adjust one movement

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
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
