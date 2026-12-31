# 54 Rename media and collections, delete collections

Status: built
Priority: P2
Size: S
Blocked by: 04
Design: none needed; words, behaviour or an existing widget

## Problem

A photo arrives as "IMG_2034.jpg" and keeps that name in Mídia and in Fundos: it can be renamed only from a run-order row (`app/item_rename.rs:298`). A collection made with a typing mistake stays forever: the library can delete one (`delete_playlist`), but nothing in the app calls it, and there is no function to rename one.

## What

- The tiles in Mídia and Fundos get "Renomear" in their menu, and F2 is not used for it: F2 hides the text.
- Each collection gets "Renomear" and "Excluir" on a right click and in a "⋯". Excluir says "As mídias continuam na biblioteca" and has undo.

## Done when

- Tests: rename seen in Mídia, Fundos and the run order at once; an empty or repeated collection name; deleting the open collection goes to "Toda a mídia".
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- "Renomear" is in the right-click menu of a Mídia tile and in the menu of a Fundos tile. It opens the same prompt as renaming a run-order row.
- Each collection except "Fundos" has a "⋯" after its chip and the same menu on a right click: "Renomear" and "Excluir".
- "Excluir" does not ask. The notice says "Coleção X excluída. As mídias continuam na biblioteca." with "Desfazer" (also Ctrl+Z), which puts it back with its files.
- Fundos has no collection menu of its own: the collections are managed in Mídia.
- Screenshots show the chips; no design state opens the menus.
