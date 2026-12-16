# 06 The item menu takes the settings

Status: open
Blocked by: 03, 04, 05
Design: ../reference/centre-deck-menu-pt-br-1080.png, ../notes.md#the-item-menu

## What

In `crates/patmos/src/app/view/run_order.rs` (`entries`, `Menu`) and the app handlers.

- Add the entries of the table in notes.md "The item menu", per kind, after today's first
  entries and before Subir / Descer / Remover. Each value shows muted on the right; a submenu
  has `Icon::CaretRight`. The kit menu may need a value slot and submenus: if so, add them to
  `patmos-kit` first, in this ticket, with a gallery entry.
- **Song:** "Modelo de letra ›" holds today's model list (moves from `template_label` / options
  as flat entries into the submenu); "Gravar tempos" and "Editar arranjo".
- **Deck:** "Encaixe do arquivo ›" (four radio entries, applies to the selected images, or all),
  "Tempo por imagem ›" (today's presets and "Outro…"), "Repetir no fim" (check), "Renomear…".
- **Video:** "Ao terminar ›" (Voltar ao fundo / Repetir / Manter último quadro, radio),
  "Encaixe do arquivo ›".
- **Image:** "Encaixe do arquivo ›".
- The centre's "⋯" (ticket 01) shows the same menu; nothing else to do there.

## Done when

- Behaviour: `entries` tests per kind with the new entries and their checked values; each new
  action reaches its handler (encaixe written to the file, end action stored, interval, loop).
- Fit: the menu fits at 960×510 in both languages; long values ellipsize.
- Look: `scripts/view-screenshots.sh centre-built`; the deck-menu reference matches. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

