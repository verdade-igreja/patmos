# 05 Notice when the projector is plugged in or drops

Status: built
Priority: P1
Size: L
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

The screens are listed once, in `resumed` (`monitors.rs:265`). Open Patmos before the projector is on and it says "Só há uma tela… Use --output-monitor", which a volunteer cannot do, and the projector never appears in Telas until a restart. The Telas row reads that same fixed list (`output_row`, `app/settings.rs`), so if the cable drops mid-service it still says the projector is there.

## What

- Read the screen list again when it changes (a slow check, about every 2 s, on the event loop thread; see docs/speed.md §1).
- The saved projector appears: the output opens on it, fullscreen, keeping what is live. A first-time screen: the notice bar offers "Usar como tela da igreja".
- The projector goes: Programa says "Projetor desconectado", the Telas row and the menu dot turn red. The output never jumps to the operator's own screen. When it returns, it resumes.
- The one-screen text becomes "Nenhum projetor encontrado. Ligue o cabo: o Patmos percebe sozinho."

## Done when

- Tests feed a changing screen list: absent then present, present then absent then back, reordered.
- By hand on Linux with `scripts/virtual-desktop.sh`, and with a real cable on Windows. Write down which were done.
- `scripts/check.sh` passes.

## Notes from implementation

The code at this branch already listed the screens again in `about_to_wait` (since 744a5a2), not only in `resumed`. That walk ran on every event-loop pass. Listing now waits about 2 s, and the operator window asks for a wake at that interval.

A missing projector no longer opens a window on the operator's screen. `WindowedNoMonitor` keeps the output closed. `--windowed` still opens a window. One screen left is always `None`. With more screens, a name match also needs the same size, and a device match is refused when both names are known and differ. The operator window's screen comes from `Frame::winit_window()` and `Window::current_monitor()`, matched to the list by device. The output stays off that screen unless Telas, or `--output-monitor`, chose it.

When a screen that is not the saved projector appears, the notice offers "Usar como tela da igreja". With no saved projector, a screen that appears after launch is offered the same way, and the output stays closed until that click. The button belongs to that notice only, and the offer ends when the screen is unplugged. Two screens already there at launch still open on index 1, or on the other one when the operator window is on index 1. `appeared` compares identity, not size, and never offers the screen the output is already on. `--output-monitor N` still wins over the saved screen.

Checked by test: absent then present, present then absent then back, reordered list, first-time extra screen, first-time screen that appears after launch, two screens at launch, twin "Generic PnP Monitor" names, a device number that moved to the laptop, a resolution change, the operator window's screen, `--output-monitor` over the saved screen, one screen at start, Programa caption "Projetor desconectado", Telas row red.

`scripts/virtual-desktop.sh` ran on this Linux machine: one operator window on the virtual 1920×1080 screen. That script's Xvfb has a single screen (`maximum 1920 x 1080`), and `xrandr --setmonitor` did not add another, so plug, unplug and replug could not be done there.

Not checked: a real cable, Windows, macOS, a real projector.

`the_default_monitor_does_not_exist_on_one_screen` now asserts that `WindowedNoMonitor` is not a window. `live_monitor_caption` takes a `projector_gone` flag; existing assertions pass `false`. The test that only asserted `LIST_EVERY` was removed.
