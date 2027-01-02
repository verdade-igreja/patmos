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

2027-01-01 (Claude): the expanded Fundos panel is gone. Its expand button opens the library on
what can be a background (no tab lit: images, videos and fundos animados together), and "Novo
fundo" opens the editor the way "Criar ▸ Fundo animado" does. Typing "músicas" in Ctrl/Cmd+K finds
"Letras". Compared on a virtual screen at 1920×1080; the small windows have no new view.

What the old page and the expanded panel did, and where it is now:

| Before | Now |
| --- | --- |
| Pick a look for behind the words | click it in the strip, or the library ▸ "Fundos animados" |
| See which one is live | the amber edge in the strip; Programa |
| Turn it off | F4, or "Tirar fundo" in the tile's menu |
| Filter by colour | "Cor" and the search of the strip |
| Favourites, "Só favoritos" | "Favoritar" in the tile's menu; "Só favoritos" in the library's order menu |
| A new one | "Novo fundo" in the strip; "Criar" in the library |
| Quick colours, preview, "Todos os ajustes…" | the item's pane and its "Editar" page |
| "Usar agora" | "Pôr no ar" and "Usar como fundo do roteiro" in the pane |
| Edit, delete | the tile's menu; the pane |
| Export a video | "Vídeo" in the pane; "Exportar vídeo…" in the tile's menu |

Left: the Configurações page's own code, now [12](12-remove-the-settings-page.md); the volunteer
test of 15-ux/38, which needs a person; the owner has not seen the lists above.
