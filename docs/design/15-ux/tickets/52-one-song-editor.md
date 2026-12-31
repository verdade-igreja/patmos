# 52 One place to change a song's arrangement

Status: built
Priority: P2
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

"Editar arranjo", in the run-order row menu and in the centre's menu, still opens the old page (PNG `today-panels-arrangement`): "←", "→", a red "Remover", codes such as V1 and C, and a green "Salvar". The song page already edits the arrangement by dragging named sections, and saves by itself. Two editors for one thing, with different rules, and the older one uses red and green where the rest of the app does not.

## What

- "Editar arranjo" opens the song page with the arrangement focused.
- First check what only the old page can do: an arrangement for this run-order item alone, "+ instrumental" and "Restaurar". Each one goes to the song page, with a clear choice between "Só neste roteiro" and "Na música".
- Then delete the old arrangement page and the old song editor page (`Page::SongEditor`): only tests open its remaining path (`EditorRequest::NewVersionPick`).

## Done when

- Tests: both menus open the song page; an arrangement for one run order leaves the song and other run orders as they were.
- The two pages, their strings and their design states are gone.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- "Editar arranjo" (run-order row menu and centre menu) opens the song page.
- From a run-order item the arrangement column has "Só neste roteiro" / "Na música" and "Usar o da música". It starts on "Só neste roteiro". "Usar o da música" is enabled only when the item has its own arrangement. The lyrics, title and versions are always the song's.
- From the library or a search result there is no choice: the arrangement is the song's.
- "+ instrumental" is in "+ Adicionar seção".
- Renaming a section or its code is done in the lyrics text, so the table of codes is gone.
- The old arrangement page, the old song editor, their strings, design states and the saved song draft (`ui_draft_song`) are gone. A draft left by an older version is ignored.
