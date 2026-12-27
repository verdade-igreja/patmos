# 85 The projection opens on a quarter of the screen on Windows

Status: open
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
- The output still fills the screen under GNOME.
- The owner opens Patmos on the church's Windows computer and the picture fills the projector at once, also after F7 twice.
- `scripts/check.sh` passes.

## Notes from implementation
