# 85 The projection opens on a quarter of the screen on Windows

Status: built
Priority: P1
Size: S
Blocked by: none
Design: not needed

## Problem

Reported by the owner, 2026-12-27: "bug on Windows, when Patmos opens it fills just 1/4 of the projection screen. I have to switch to another screen, and then put back to the actual screen so it fixes it."

## Cause

The output's window builder asked for fullscreen and also for a 960x540 size. egui creates the window, which goes fullscreen, and then asks for the builder's size again, because only then it knows the screen's scale (`apply_viewport_builder_to_window` in egui-winit 0.38). Windows obeys: the window shrinks to 960x540, a quarter of a 1920x1080 projector. winit still counts it as fullscreen, so asking for the same fullscreen again does nothing. Only a change of screen sets the size again.

F7 off and on opens a new window, so it had the same bug.

## What

- The fullscreen output asks for no size. The windowed output keeps its own.

## Done when

- A test on Windows opens the real window and finds it as large as its screen. It fails before the fix.
- The same test passes under GNOME on a virtual screen.
- The owner opens Patmos on the church's Windows computer and the picture fills the projector at once, also after F7 twice.
- `scripts/check.sh` passes.

## Notes from implementation

- `the_output_fills_its_screen_when_it_opens` opens the window that `output_builder` describes. On Linux it is ignored by default: it needs a window manager, so it is run by hand under `gnome-shell` on Xvfb.
- `scripts/virtual-desktop.sh` has one screen, and since ticket 05 one screen never gets a projection. So the script no longer shows the output window; the test above does.
- Windows CI, 2026-12-27: before the fix the window was 960x540 on a 1024x768 screen; after it, the window is as large as the screen. The church computer is still to be checked by the owner, on a build with this fix.
