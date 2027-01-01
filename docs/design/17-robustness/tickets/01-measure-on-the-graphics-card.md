# 01 Measure frames on a real graphics card

Status: open
Blocked by: none

## Why

Every smoothness check so far ran with software rendering. Many boxes of `.scratch/smooth-picture` say "not checked: smoothness on a real graphics card".

## What

- A command that renders the output offscreen on the machine's graphics card and prints frame time (median, worst 1 %, frames over 16.7 ms), opening no window on anyone's screen.
- Cases: still background with text; a 1080p video; a fundo animado; a fade between two of them.
- If it cannot be done offscreen, write why here and what the owner would have to run.

## Done when

- The command and the numbers of each case are written here, with the graphics card they were taken on.
- The command refuses, or says so, when it would measure software rendering.
