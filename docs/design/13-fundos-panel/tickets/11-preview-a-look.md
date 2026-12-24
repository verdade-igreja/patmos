# 11 "Preview" for a fundo animado look, playing in a window

Status: done. Asked by Gustavo on 2026-12-24.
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

The file preview stays. The picture now fills the sheet, keeping its shape, up to the window. A look has the same "Pré-visualizar" / "Preview" entry, opens the same sheet, and plays at the projector's shape. Right-click does not put anything on the projector. Esc and Fechar close the sheet and stop the extra animation.

Opened `target/design/fundos-ticket-11/fundos-look-preview-{pt-br,en}-{680,1080}.png`. The sheet is large, the title is "Raios de luz" / "Light rays", Fechar / Close is the red button, the sample text sits on the look, and the look is painted (rays on a dark field). There is no reference PNG for this state. The design harness now installs the backdrop engine, otherwise the look painted black. The fixture uses 16:9; the real sheet uses the projector's shape.

Fit at 1280×680 in pt-BR and en: the sheet stays inside the window and does not scroll.
