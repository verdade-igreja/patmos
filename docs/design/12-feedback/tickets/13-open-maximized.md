# 13 Patmos opens maximized

Status: done
Design: owner, 2026-12-18: "make Patmos open full screen."

## What

- The operator window (`operator_viewport` in `crates/patmos/src/main.rs`) opens maximized:
  `ViewportBuilder::with_maximized(true)`, on Windows (frameless) and macOS. Maximized, not
  exclusive full screen: the taskbar / menu bar stay, so a volunteer can still reach other apps.
- When the window size is given on the command line (`args.operator_size` came from a flag, e.g.
  for screenshots or `--windowed` testing), keep that size and do not maximize. Look at how
  `operator_size` gets its default to tell the two apart (make it an `Option` if needed).
- The output window (projector) is unchanged.
- On Windows a frameless maximized window must not cover the taskbar; check the existing
  `window_edges.rs` / maximize handling and use the same path as the top bar's maximize, if any.

## Done when

- Tests: `operator_viewport` maximizes by default and does not when a size was passed (extend the
  test near `operator_viewport("Patmos", [1280.0, 680.0])`).
- `scripts/check.sh` passes.

## Notes from implementation

- `operator_size` is now `Option<[f32; 2]>` with no clap default. Absent flag → `operator_viewport`
  sets `with_maximized(true)` and keeps inner size 1280×860 as the restore size. `--operator-size`
  keeps that size and sets `with_maximized(false)`.
- Maximize is the same winit path as the top bar (`ViewportCommand::Maximized`). On Windows,
  winit's `WM_NCCALCSIZE` handler limits an undecorated maximized window to the monitor work area,
  so the taskbar stays. `window_edges.rs` already hides resize strips while maximized.
- The output window is unchanged. No UI strings, so i18n files were not touched.
- This ticket has no screen or reference PNGs; nothing to compare in screenshots.
- Open: not launched on a real Windows desktop here (this machine is macOS). The unit tests cover
  the viewport flags only.
