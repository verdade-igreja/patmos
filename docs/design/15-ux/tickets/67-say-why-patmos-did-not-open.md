# 67 Say why Patmos did not open

Status: open
Priority: P2
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

When Patmos is already open, only Windows shows a message (`die`, `patmos/src/main.rs`). On Mac and Linux the text goes to a terminal nobody sees. When the graphics cannot start, no system shows anything. The volunteer clicks the icon and nothing happens.

## What

- Opening Patmos a second time brings the open window to the front. Where that is not possible, a message says it is already open.
- Any other failure to start shows a message on all three systems, in plain words, with the place of the log.

## Done when

- Tests: the text for each failure.
- By hand on each system that is available. Write down which.
- `scripts/check.sh` passes.

## Notes from implementation

Code and tests are in; the ticket stays open until it is tried by hand.

## Built

- A second Patmos asks the running one to restore and focus its window (a port on 127.0.0.1, written to `patmos.front` beside the library) and ends quietly. On Wayland, or if nobody answers, it shows "Patmos já está aberto".
- A missing data folder, a library that does not open, and a window or graphics failure (error or panic before the window) show a message box on all three systems with the log's path. The library's message keeps the error's own text.
- `--import` stays in the terminal: no message box.
- Tried by hand: on none of the three systems. The agent that built this could not open windows on the computer. Still to try: second start on macOS, Windows and Linux (X11 and Wayland), and the graphics failure. On Linux the box needs `zenity`.

Tried by hand, 2026-12-31, on Linux, GNOME on X11 on a virtual screen (software graphics):

- A second start with another window on top: Patmos came to the front and the second one ended.
  Restoring a minimized window was not tried: minimizing did nothing on that screen.
- No graphics driver: Patmos ended with code 0 and showed nothing, because eframe logs the error
  and does not return it. Fixed in `main.rs` (a run that never made the app is a failure); the
  message box then showed, with the log's path.
- Still to try: macOS, Windows, Linux on Wayland.

