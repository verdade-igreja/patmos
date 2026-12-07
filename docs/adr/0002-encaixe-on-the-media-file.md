# ADR 0002: encaixe lives on the media file, and a thumbnail's width follows the picture

Status: accepted, 2026-12-07.

## Context

A picture meets the output frame in one of four ways: Preencher, Ajustar, Esticar, Original.
The same file is a lyric background, a background video, a deck image, an image item and a video.
The library, the backgrounds panel and a deck also show that file as a thumbnail.

## Decision

1. **Encaixe is one value on the media file** (`fill`, `fit`, `stretch` or `original`, default
   `fit`). A lyric background and a deck image of the same file cannot differ. There is no second
   encaixe on an item, a deck slot or an event.
2. **A thumbnail's width follows the picture's aspect** at the shared row height, up to twice that
   height. The tile shows the whole picture. This is an exception to the Still rule that a
   rectangle never depends on content. Hover, focus and selection change only colours, so the
   rectangle still does not depend on state.

Rejected: one encaixe per use. Rejected: a fixed 16:9 tile with bars inside it.

## Consequences

- Changing the encaixe repaints every place that file is showing.
- An existing library gains the column as `fit`. Lyric backgrounds that used to cover now
  letterbox until the operator chooses Preencher.
- Thumbnails of different pictures in one row have different widths. A missing pixel size stays
  16:9.
