# 03 "Usar agora" waits until the look can be drawn

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 01
Suggested model: Opus
Design: none (no visual change)

## What

A movement that was never used must compile its shader first. `Engine::draw` in
`crates/patmos-backdrop/src/gpu.rs` draws nothing until then, and `State::put_live` does not check. By
reading, the projector could go black behind the lyrics for that time. **Not seen in the app: reproduce
first**, with `MESA_SHADER_CACHE_DISABLE=true` and a scene no saved look uses.

**What the projector thread changed (merge 3bf5cd2).** The projector now has its own renderer and its own
`Engine`, made by `Engine::for_renderer` through `share_engine` in `crates/patmos/src/backdrop.rs`:

- With the same surface format as the operator window, both share compiled shaders.
- With another format it has its own set. It asks for the shaders known when the projector opens; a look
  put live later is asked for only by the first `write` on that thread.
- So "ready" is a question for the engine that draws, not for the operator window's engine.

**Rule:** until the new look can be drawn on a surface, that surface keeps the background it was showing:
the previous look, or what was there with the layer off. The words never wait: a slide change during the
compile shows at once.

- `Engine` reports whether a recipe is ready, and asks for it when it is not.
- Do not reuse `choose` in `app/projector/render.rs` as it is. It holds the whole previous frame, words
  included, and gives up after `HOLD` (500 ms); a compile can take longer. Hold only the `Picture` of the
  backdrop.
- Cover the three places that paint it: the projector's thread, the live monitor (Programa) in the
  operator window, and the old output window (`PATMOS_OUTPUT=viewport`).
- `picture_wake` already wakes both windows when a shader is ready.
- When only the look's scenes are the same (new colours, brightness, speed), nothing waits.
- A second "Usar agora" during the wait: the newest look wins.
- If the shader never becomes ready, keep the old background and log it. No blocking wait on any window
  or render thread.

## Done when

- A test at the seam that chooses the picture: with a look that is not ready, the previous one is
  painted, and the new one as soon as it is ready. Also from "layer off", and with two looks put live in a
  row.
- A test that a slide change during the wait is painted at once.
- With the shader cache off, a scene never compiled before is put live and no black frame shows on the
  projector. Write down how it was checked, for the same and for a different surface format if one can be had.
- `PATMOS_STALL_TEST=1` still says PASS with the fundo animado live (docs/research/projector-thread-check.md).
- `scripts/check.sh` passes.

## Notes from implementation
