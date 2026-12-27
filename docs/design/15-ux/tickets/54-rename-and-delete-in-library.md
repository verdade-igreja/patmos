# 54 Rename media and collections, delete collections

Status: open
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
