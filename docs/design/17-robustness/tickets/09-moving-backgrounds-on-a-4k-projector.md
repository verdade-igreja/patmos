# 09 Moving backgrounds on a 4K projector

Status: open
Blocked by: 01

## Why

`MEASURE_4K=1 scripts/measure-frames.sh`, Intel Graphics (ADL GT2), 2027-01-01: Meadow · Warm Glow 38.5 ms a frame, Watercolor · Fresh Mint 37.8, Marbled Ink 33.2, Sky Lanterns 32.6. Video, stills and fades stay under 8 ms.

## What

Draw the moving background into a picture of at most 1920×1080 and scale it to the projector. The words stay at the projector's own size.

## Done when

- No ready look is over 16.7 ms at 4K.
- At 1080p nothing changes, to the byte.
- A 4K picture before and after is compared for the looks with thin lines (sparks, glitter, comets).
