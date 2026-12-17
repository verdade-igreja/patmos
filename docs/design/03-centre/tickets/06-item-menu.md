# 06 The item menu takes the settings

Status: done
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

The kit menu row gained a muted value and a caret, and a submenu drawn as an area beside the parent: egui keeps one popup, so a nested popup would close it. The centre "⋯" shows that menu and now stays open across frames (`open_memory`); it is still dimmed unless the open item is the selected run-order row. "Modelo de letra ›" is the old model list. A choice sets the item's template and, when that item is the selected row, reaches `SongIntent::Model`. Encaixe writes the selected files of that item, or every file of it when none is selected. A video with no stored end shows "Voltar ao fundo" checked.

Look, `scripts/view-screenshots.sh centre-built` against `centre-deck-menu`, both languages at 1080. The values match ("Ajustar" / "Fit", "10 s", the repeat checked, "Renomear…" / "Rename…", carets). Differences:

- The reference ends with "Abrir no Montar" / "Open in Montar", then "Remover do roteiro" / "Remove from the run order". The built menu keeps Montar's Subir, Descer and Remover. "Abrir no Montar" is not an app action.
- Those two rows, and the kit row at 30 against the reference's 28, make the menu tall enough to cover "Adicionar imagens" / "Add images". The reference ends above that box.
- The reference groups Renomear with "Abrir no Montar" and draws the second hairline only above the danger row. The built menu draws the move-group hairline above Subir, so Renomear is its own group.
- The tick is the kit's accent "✓". The reference paints `Icon::Check` in the primary text colour.
- The kit frame is the raised menu (shadow). The reference is a flat card with a control-coloured stroke.

