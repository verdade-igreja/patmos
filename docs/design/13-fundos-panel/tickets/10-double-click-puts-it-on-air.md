# 10 A background asked for goes on the projector at once

Status: open. Asked by Gustavo on 2026-12-24.
Blocked by: none
Suggested model: Opus
Design: no new controls. The tiles and their menus stay as built.

## Problem

Double-clicking a background (image, video, generated still or fundo animado) with no text on the
projector changes nothing: the output has no live item, so it stays black. It shows only after a text
goes on air.

## What

Two ways to ask, two results.

- **The on-air gesture** (a double click with preview mode on, a click with it off, the same rule as
  today) puts the background on the projector **now**, with or without a text.
  - Nothing on air: the projector shows the background alone.
  - A song or a text is on air: the background changes behind it. The text stays.
  - A picture or a video from the run order or the library is on air (it fills the screen): the
    background takes over. That item is no longer live.
  - "Hide all" or "Hide background" is on: it is lifted, so the background is seen.
- **"Usar como fundo" / "Use as background"** on the right-click menu sets the background and does
  **not** put anything on the projector by itself: with nothing on air it waits for the next text, as
  today. With a text on air it changes behind it, as today. Files and fundo animado looks both have it.

Rules that stay:

- While a recording is open nothing goes on air.
- "Freeze" stays frozen: the change shows when the operator unfreezes.
- A closed projection stays closed; opening it shows what was asked for.
- A background kept from last week does **not** appear by itself when the app opens. Only a gesture
  made now shows a background alone.
- F1 (reset) takes a background shown alone off the projector, like any live item.
- The next text goes on air over that background, with the usual fade.

## Done when

- Tests, failing first: each of the four cases above for a file and for a fundo animado look; the menu
  entry with nothing on air leaves the output black, and the next song shows over that background;
  startup with a stored background override leaves the output black; F1 clears it; a recording blocks
  it.
- The operator's live preview shows what the projector shows.
- `scripts/check.sh` passes.

## Notes from implementation
