# 02 Smooth preview and speed

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 01
Suggested model: Sonnet
Design: none (no visual change)

## What

Three problems found by reading. **None was seen in the app. Reproduce each first**, with a test where
possible, and report any that does not happen.

**A. A new speed makes the picture jump.** `patmos_backdrop::phase` is the elapsed time modulo the loop,
so a new loop length lands on another phase. In `crates/patmos/src/backdrop.rs`:

- `set_speed`: move `draft_started` so the phase at that moment stays the same.
- `put_live`: when the new look has the same scenes in the same order as the live one, move
  `live_started` the same way. With other scenes, leave the clock as today.
- While frozen, "now" is `live_held`: the held frame must not change.

**B. The preview may stand still.** `app/mod.rs` asks for repaints when `Topic::Plugins` is open
(`plugins_open`), but not for `Sheet::Fundo`. Opened from the Fundos strip, the sheet's preview should then
move only when something else repaints the window. Ask for repaints while the sheet is open too.
Since the projector has its own thread (3bf5cd2), its frames no longer drive this window, so test with
the projector on and nothing animated on air.

**C. Long exports on Windows.** church-backdrop drains the device after each frame
(`src/export.rs`, `device.poll(wgpu::PollType::Poll)` right after `unmap`): without it, a long export
crashed the Windows driver (STATUS_ACCESS_VIOLATION). `Offline::render_frame` in
`crates/patmos-backdrop/src/export.rs` has no such call. Port it with its comment. This crash cannot be
reproduced on Linux; say so in the notes.

## Done when

- The phase before and after a speed change is equal within 0.001, for the draft and for `put_live` with
  the same scenes. Round the loop's end correctly (phase 0.999 and 0.001 are neighbours).
- A speed change while frozen leaves the live frame as it was, and unfreezing continues from it.
- A test shows the window keeps repainting with the sheet open and nothing on air, and stops when it
  closes.
- The ignored GPU tests of `patmos-backdrop` pass on a machine with a GPU.
- `scripts/check.sh` passes.

## Notes from implementation
