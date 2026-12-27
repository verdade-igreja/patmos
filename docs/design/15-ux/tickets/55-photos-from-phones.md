# 55 Accept the photos and videos people really send

Status: open
Priority: P2
Size: M
Blocked by: 26
Design: none needed; words, behaviour or an existing widget

## Problem

Patmos takes png, jpg, jpeg and webp images, and mp4, mov, mkv, webm and m4v videos (`patmos-library/src/media.rs:50`). iPhones save photos as HEIC, so "põe essa foto" from an iPhone is refused, and the file picker hides it. GIF, BMP and AVI are refused as well.

## What

- HEIC and HEIF are converted to JPEG on import, turned the right way up, off the window thread. Check the decoder's licence and its build on the three systems first; if it does not fit, use the system's own decoder and say here where that leaves Linux.
- BMP becomes PNG. AVI is played by mpv as it is. A GIF that moves is a video, and a still one is an image.
- Anything else is refused in plain words, with what to do: "Patmos não abre .psd. Exporte como JPG ou PNG."

## Done when

- Tests: one file of each type, a rotated photo, a damaged HEIC, a refused type.
- Imported from the button, by drag to the run order, to Mídia and to a deck, with the same result.
- `scripts/check.sh` passes.

## Notes from implementation
