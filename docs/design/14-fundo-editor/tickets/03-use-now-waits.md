# 03 "Usar agora" waits until the look can be drawn

Status: done. Gustavo said so on 2026-12-24: build all tickets.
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

Reproduced first, with `MESA_SHADER_CACHE_DISABLE=true`. `Engine::draw` of scene 15 (in no saved look) left the target black until the shader compiled. On the old chooser (`choose_shown` returning the wanted picture) these failed:

- `a_look_that_is_not_ready_keeps_the_previous_one_until_it_is`
- `from_layer_off_the_background_stays_until_the_look_is_ready`
- `two_looks_put_live_in_a_row_keep_the_last_shown_until_the_newest_is_ready`

`a_colour_change_on_the_same_scenes_does_not_wait` already passed on that stub, because the test asks the chooser with ready true. The GPU test is what shows that a brightness change on the same scenes stays ready.

Each paint path holds its own last backdrop `Picture` (`Shown`) until the engine that draws that surface reports the new recipe ready. Words stay on the published frame. The projector's texture `choose` is unchanged.

Projector check, shader cache off, HDMI-2, same surface format as the operator (both windows on one GPU): a never-compiled overlay or base (Ondas, Horizonte, Bokeh, Neve, Contornos) was put live; 30 fps captures showed the previous look, then the new one, with no black frame. During the Neve wait a slide key changed the lyrics while Bokeh stayed. A brightness change on Aurora did not log a wait. From "Tirar fundo", the black layer-off picture stayed, then Contornos. The old output window (`PATMOS_OUTPUT=viewport`) did the same for Contornos after Aurora. A different projector surface format was not available on this machine; the ignored GPU test compiles `Rgba8Unorm` and asks `for_renderer(Rgba8UnormSrgb)`, which is not ready until that format's own compile finishes.

`PATMOS_STALL_TEST=1` with Aurora live: `PASS` (own thread). `scripts/check.sh` passed.

Choices the ticket left open:

- Ready is asked of the drawing engine; if it is not ready, that engine is asked to compile. No window or render thread waits.
- Layer off paints at once. With no GPU (unit tests) the wanted picture paints.
- A wait is logged once; after 2 s still not ready, a warning is logged and the old background stays.
- While a surface is holding, it keeps painting so the new look can appear as soon as it is ready.

Not verified: a real projector whose surface format differs from the operator window.
