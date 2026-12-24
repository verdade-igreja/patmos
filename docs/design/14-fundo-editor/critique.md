# 14 Fundo animado editor: critique of today's editor

Written 2026-12-24 for ticket 04, before the design screen. It walks today's editor
(`editor` in `view/fundo.rs`, the `fundo-sheet` state of `today-panels`, and
`plugins-fundo-edit`) against [principles.md](../principles.md), as a volunteer who has
never opened it.

The screen is a big sheet over the live window. The projector keeps the earlier look
until "Usar agora".

## Five minutes: the recipe has controls the editor does not show

- **Place:** the right column.
- **Today:** movement, two colour rows, brightness, speed as Calma…Rápida, name.
- **Missing:** vignette, grain, zoom, variation, hue, saturation, lights 2 and 3, the 16
  colour schemes, the 136 ready looks, randomize, typed BPM, export size and format.
- **Smallest change:** three tabs (Básico, Cores, Camadas) so a volunteer can stay on the
  first, with Modelos… and Sortear one click away.

## Recognition: pack scenes have no Portuguese names

- **Place:** the movement list.
- **Today:** scenes 20–81 fall back to English.
- **Smallest change:** ticket 06 names them. The design fixture uses the 20 base names.

## Glance: speed has no number

- **Place:** Velocidade.
- **Today:** the ends say Calma and Rápida; the loop length is hidden.
- **Smallest change:** show the seconds, and put typed BPM and beats beside them.

## Few choices: "Outra…" asks for a hex code

- **Place:** Cor do fundo, Cor da luz.
- **Today:** a prompt for `#8a4dff`.
- **Smallest change:** a colour picker (hue, shade, hex) in the editor. The quick panel
  keeps today's prompt.

## Still: the preview is always 16:9

- **Place:** the left preview.
- **Today:** a 16:9 picture, even when the projector is another shape. No sample lyrics.
- **Smallest change:** fit the picture in a reserved 16:9 area, and a switch for sample
  lyrics that never moves the controls.

## Visible modes: Camadas lists movements but cannot adjust one

- **Place:** Movimentos.
- **Today:** three rows, add and remove. Strength, zoom, variation, hue, saturation and
  overlay speed stay hidden.
- **Smallest change:** pick one movement, then change only that one. On the base,
  strength and speed × stay dimmed in place.

## Standby: export has no choices

- **Place:** Exportar vídeo…
- **Today:** always 1920×1080, 24 fps, H.264.
- **Smallest change:** a card for size, frame rate and format before the file dialog.
