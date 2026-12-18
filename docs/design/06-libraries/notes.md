# 06 Libraries: one Biblioteca page with Músicas, Slides and Mídia

Pre-approved by the owner on 2026-12-18 ("I am pre-approving them"). It is drawn from the
wireframes `wire-library-songs` and `wire-library-media` ([wireframes/notes.md](../wireframes/notes.md),
markers 1–7 and 15–17). The page is the real view: `crates/patmos/src/app/view/library.rs`,
rendered by the screen `today-panels` (states `songs`, `songs-detail`, `slides`, `media`).

## The choices (pre-approved)

- **Topics are pages.** Biblioteca, Roteiro and Configurações open in the centre column with
  "← Voltar" (Esc), not as floating panels. The run order, Programa and the F-keys stay in
  reach. Only sheets float (phase A, a043e42).
- **The detail window is gone.** A song clicked in Músicas is shown on the right of the list,
  as it will look: the version pills, the arrangement as one line ("ARRANJO …"), and its slides
  as a grid. "Editar" opens the song page; "•••" holds Nova versão, Renomear, Exportar and
  Apagar.
- **One song at a time.** A click chooses one song (it replaces the previous choice); the
  version pill chooses the version to add. Mídia keeps Ctrl/Cmd+click and Shift+click for
  several files.
- **Collections by the right-click menu, not by drag.** A tile's menu says "Pôr em <coleção>" /
  "Tirar de <coleção>". Drag onto chips is left for later: the menu is easier for a volunteer
  and works on a trackpad. The per-tile Culto / Infantil toggles are gone.
- **The foot says what happens.** On the left, a muted hint: how the tab works, the chosen file,
  or "n escolhidos". On the right, the tab's one plain action ("Mostrar agora" for a song,
  "Usar como fundo" for one file; Slides has none) and the blue "Adicionar em <seção>" with
  the ↵ cap. Enter and a double click do the same.
- **Anúncios is not a tab yet.** It stays its own page until part 09 rebuilds it.

## References

| Reference | State |
| --- | --- |
| `reference/library-songs-detail-<lang>-1080.png` | Músicas, "Luz na escada" chosen, version Acústica, adding in Louvor |
| `reference/library-media-<lang>-1080.png` | Mídia, all media, Recado.png chosen, two collections |
| `reference/library-slides-<lang>-1080.png` | Slides, five decks and the two new-deck rows |

## Layout

- **Header:** "← Voltar", the tab's title; on the right the Outline "Adicionando em <seção>"
  with CaretDown (`TARGET_W` 260): a menu of the run order's sections and "Fim do roteiro".
- **Tabs:** kit `segmented`, `TABS_W` 330.
- **Músicas / Slides:** a list column (`LIST_SHARE` 0.42 of the body, at most `LIST_MAX_W` 400)
  with the search on top, borderless rows (the chosen one `accent.bg` with an `accent.base`
  border), and dashed "+ Nova música" / "+ Importar pasta…" (Slides: "+ Novo deck de imagens…",
  "+ Novo deck de uma pasta…") rows at its end. Right of it, the song or "Clique numa música
  para ver os slides."
- **Mídia:** search, Tudo · Imagens · Vídeos (`FILTER_W` 270) and "Importar…" (`IMPORT_W` 132)
  on one line; the collection chips ("Toda a mídia · 8", "Culto · 4", then a dashed
  "+ Nova coleção" that turns into a name field); a 16:9 grid (`TILE_MIN_W` 180, at most
  5 across) with "no roteiro" top-left and "▶ 0:32" bottom-right. A video without a frame yet is
  black with a small film mark.
- **Foot:** hint, plain action (`PLAIN_W` 170), blue add (`MAIN_W` 260).
