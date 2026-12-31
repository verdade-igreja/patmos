# 55 Accept the photos and videos people really send

Status: built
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

## Built

- HEIC decoder: `heif-oxide` 0.4 (MIT or Apache-2.0), pure Rust with `rust_h265` under it, so the same code builds on Linux, macOS and Windows and no system decoder is needed. It applies the file's rotation and converts Display P3. It is a young crate: a panic in it is caught and reported as a damaged file. HEVC is patent encumbered; the decoder's licence does not cover patents.
- HEIC and HEIF are stored as JPEG (quality 92), BMP and a still GIF as PNG, a moving GIF and AVI as video. A JPEG with a rotation in its EXIF is rewritten upright too.
- A converted file leaves the original where it was (other imports move the file, as before).
- AVIF stays refused, like any other type: "O Patmos não abre .avif. Exporte como JPG ou PNG."
- Unsupported files dropped on the run order or on a deck are now named instead of ignored.
- A moving GIF picked for a deck is left out, with "um vídeo não entra nele".
