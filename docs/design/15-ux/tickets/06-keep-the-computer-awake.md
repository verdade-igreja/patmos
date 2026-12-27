# 06 The computer must not sleep during a service

Status: built
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

Nothing in the code asks the system to stay awake (no inhibit, no `SetThreadExecutionState`). During a long sermon with one still slide, the screen saver or sleep can reach the projector.

## What

- While the projection is shown, hold a "display on" request: Windows `SetThreadExecutionState`, macOS an IOKit assertion, Linux the desktop portal or logind inhibit.
- Release it when the projection is hidden (F7) or Patmos closes. A failure is logged, not shown.

## Done when

- A test on a fake system layer: held with the projection, released without it and on exit.
- By hand, with a 1-minute screen timeout, on each system that is available. Write down which were done.
- `scripts/check.sh` passes.

## Notes from implementation

While F7 has the projection shown, Patmos holds a display-on request. F7 hides it, and closing Patmos releases it. A failure is logged and not shown.

Linux, Windows and macOS sit behind one `DisplayHold` trait. Tests use a fake. Linux starts `systemd-inhibit` (logind) for idle and sleep, running `cat` with a stdin pipe that Patmos holds. Closing the pipe, or the death of Patmos, ends `cat` and the inhibitor. The desktop portal was not used: Cargo.lock has no D-Bus crate. Windows calls `SetThreadExecutionState`. macOS takes an IOKit `PreventUserIdleDisplaySleep` assertion. `windows-sys` and `objc2-core-foundation` were already in Cargo.lock and are now direct dependencies of `patmos`.

Checked by test: the fake is held while the projection is shown, released when it is hidden, and released on exit; the app does the same at start, on F7, and on exit. `killing_the_parent_releases_the_linux_display_hold` is ignored in CI: it starts `systemd-inhibit`, kills the holder, and checks that neither `systemd-inhibit` nor `cat` is left. It was run by hand on this Linux machine.

Not checked: a 1-minute screen timeout on Linux, Windows or macOS. GNOME may ignore logind's idle lock for its own screen blanking; that was not confirmed. The Windows and macOS targets are not installed here, so `cargo check --target` could not compile them. A real projector was not used.
