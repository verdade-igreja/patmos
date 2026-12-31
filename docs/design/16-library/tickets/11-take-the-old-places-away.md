# 11 Take the old places away

Status: open
Blocked by: 04, 05, 06, 07, 08, 09, 10
Design: ../notes.md

## What

- Fundos: the expand button opens the library on what can be a background. The expanded panel goes (`fundos_expanded`). The strip stays, with its search, filters and rows. "Novo fundo" opens "Criar".
- Configurações ▸ Fundo animado goes (`Topic::Plugins`), and closes [15-ux/47](../../15-ux/tickets/47-one-place-for-animated.md). First list here each thing that page does, with its new place.
- Ctrl/Cmd+K finds fundos animados in the library, and old names ("Mídia", "Músicas") still find the right kind.
- The views, strings (`pt-BR.ftl`, `en.ftl`), design screens and tests only the old places used are deleted.
- GLOSSARY.md says the new names.

## Done when

- The two lists above are complete, and the owner has seen them.
- No string of the two `.ftl` files is left with nothing that reads it, checked with a search.
- The volunteer test of [15-ux/38](../../15-ux/tickets/38-five-minute-test.md) is done once on the new library: find a song by a line, add it, make an image from a fundo animado.
- `scripts/check.sh` passes.

## Notes from implementation
