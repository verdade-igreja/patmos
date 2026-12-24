# 11 "Preview" for a fundo animado look, playing in a window

Status: open. Asked by Gustavo on 2026-12-24.
Blocked by: none
Suggested model: Sonnet
Design: the preview sheet that images and videos already open from their right-click menu. Same sheet,
same size and close button; the picture inside is the look, moving.

## What

- An image, video or generated still already has a preview entry on its right-click menu. Keep it, and
  make the picture as large as the sheet allows (up to the window, keeping its shape).
- A fundo animado look gets the same entry. It opens the same sheet with the look **playing**, at the
  projector's shape. The projector is not touched.
- Right-clicking never puts anything on the projector.
- Esc and "Fechar" close it. Closing it stops the extra animation.

## Done when

- Tests: the look menu has the entry; choosing it opens the sheet and changes neither the output nor
  the chosen background; closing releases the animation; the file preview still works.
- Fit at 1280×680 in pt-BR and en.
- A screenshot of the sheet with a look in it was opened and checked.
- `scripts/check.sh` passes.

## Notes from implementation
