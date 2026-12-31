# 87 A fundo animado for one song

Status: built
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

## Built

- Under the rule that no background survives a restart, a song's own look is kept only while Patmos is open, in memory (`item_looks`), as its own file already is in effect. The library stores nothing: there is no new column, and a run order copied or made from a template does not carry it (nor, today, a song's own file). Undoing the removal of a song brings the row back with its look.
- "Fundo desta música…", "Usar só em <música>" (now on looks too) and "Usar o do roteiro" work as for files. While the open song has its own file or look, a click on any tile changes that song's. The tile of its look says it is the song's.
- A look is carried in the background's key, so two looks, or a look and a still, dissolve with the old one full under the new one. All saved looks are compiled at start and a song's look is asked for again whenever the output picks what to paint; a shader that is not ready yet is the one case that shows black for that song until it is.
- Deleting a look already asked first; the question now says when a song wears it. The look on the projector for the whole run order still cannot be deleted.
- Screenshots: the design screen of ticket 20 (`ux-background-built`) is unchanged by this.
