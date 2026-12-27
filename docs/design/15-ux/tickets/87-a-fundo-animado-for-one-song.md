# 87 A fundo animado for one song

Status: open
Priority: P2
Size: M
Blocked by: 20
Design: the look of ticket 20 as built; no new draft needed

## Problem

Ticket 20 lets a song have its own background, but only an image or a video. `items.background_media` stores a media file, and a fundo animado is a look, not a file. A click on a look while choosing for a song says so and changes nothing.

## What

- An item's own background can be a look. The library stores which one, and it travels with the item when a run order is copied, saved as a template or undone.
- "Fundo desta música…" and "Usar só em <música>" work on the Animados tab as they do on the others.
- Going from one song to the next crossfades between two looks, or a look and a still, with no black frame.
- Deleting a look that a song uses asks first, and the song goes back to the run order's.

## Done when

- Tests: two songs with two looks in turn; a song with a look, then one with a still, then one with none; the look deleted; a restart with that song on air.
- docs/speed.md is followed: the second look does not stop the first while its shader compiles.
- Screenshots compared with ticket 20's.
- `scripts/check.sh` passes.
