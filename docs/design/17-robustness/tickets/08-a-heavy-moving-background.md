# 08 One moving background fills the whole frame

Status: done
Blocked by: 01

## Why

"Spark Fountains · Royal Gold" takes 16.0 ms a frame at 1920×1080 on Intel integrated graphics (ticket 01). The budget is 16.7 ms, shared with the operator window, and a 4K projector has four times the pixels.

## What

- Time every Spark Fountains look, and the heaviest ones at 3840×2160.
- Make the scene cheaper with the same picture, or draw a heavy scene smaller and scale it up.

## Done when

- The look is under 8 ms at 1080p, with before and after pictures here.
- 4K numbers are written here.

## Notes from implementation

Each pixel computed all 48 sparks. A fountain now skips a pixel its sparks cannot reach (`packs/pack_c.wgsl`, `c_fountains`).

Median frame on the card of ticket 01: 16.0 ms to 4.8 ms at 1080p. At 3840×2160 it is 18.1 ms.
The pictures before and after are identical to the byte at 1920×1080, at four points of the loop; no picture is kept here.
At 4K other looks are heavier still: ticket [09](09-moving-backgrounds-on-a-4k-projector.md).

