# 03 Up to three movements in one fundo animado

Status: open
Blocked by: 02 (the editor sheet). Build on main after 02 is merged.
Design: owner, 2026-12-18: "the backdrop plugin should be able to combine multiple movements or
hearts; enable combining up to 3 at least."

## What

- `crates/patmos-backdrop`: a `Recipe` holds 1 to 3 layers (`MAX_LAYERS = 3`). Each layer:
  its scene (movement), light colour, brightness and speed; the recipe keeps one field (background)
  colour. Layers are painted bottom to top, each blended over the previous with additive light
  (the scenes are light on dark), so two movements read as one picture.
- `scenes.wgsl` / `gpu.rs`: render N layers in one pass (a uniform array of 3 with a count), not N
  passes per frame if avoidable. The video export (`export.rs`) renders the same.
- Serde: old saved recipes (one scene) load as a one-layer recipe. Test with a stored JSON from
  today's format.
- Editor (the sheet from ticket 02): under "Cor do fundo", a list "Movimentos" of up to three
  rows; each row: kit `Select` of scenes, its `Swatches` for light, Brilho and Velocidade sliders,
  and a Ghost remove IconButton (hidden when it is the only layer). Under the rows an Outline
  **Adicionar movimento** with Plus, disabled at three. Rows have fixed heights.
- Stock recipes are unchanged (one layer). Add two new stock looks that use two and three layers.

## Done when

- Tests: old JSON loads; a 3-layer recipe round-trips; adding a 4th is refused; the export and the
  live renderer take the same layer list; editor add/remove.
- Look: screenshot of the editor with three movements, and a picture of a 2-layer still.
- `scripts/check.sh` passes.

## Notes from implementation
