# 01 Measure frames on a real graphics card

Status: done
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

## Notes from implementation

`scripts/measure-frames.sh` (`app/measure.rs`). It paints at 1920×1080 with no window and refuses software rendering.
Taken on 2027-01-01, Intel Graphics (ADL GT2), Vulkan, Mesa 24.3, Linux. Frame times in ms, 600 frames at 60 a second:

| Case | median | worst 1 % | longest | over 16.7 ms |
|---|---|---|---|---|
| still 4K background and words | 2.1 | 3.3 | 3.5 | 0 |
| fade between two lines | 2.3 | 3.5 | 3.9 | 0 |
| 1080p video with words | 1.8 | 4.2 | 5.2 | 0 |

The 136 ready looks, median of 30 frames each: the heaviest is "Spark Fountains · Royal Gold" at 16.0 ms (ticket [08](08-a-heavy-moving-background.md)), then Meadow · Warm Glow 9.5, Watercolor · Fresh Mint 9.1, Sky Lanterns · Peach Blossom 8.6.

Not in these numbers: the operator window drawn in the same process, showing the frame on a real surface, a 4K projector, Windows and macOS.

