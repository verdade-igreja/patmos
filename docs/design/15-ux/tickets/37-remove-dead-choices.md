# 37 Remove choices that do nothing

Status: open
Priority: P3
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

The section autoplay offers "Deslizar" with the note "Deslizar ainda sai como esmaecer": a choice that is not one. The catalogs still hold about 50 strings no code uses ("A gravação de tempos chega no novo layout em breve", "Normal", "Rápido"), which mislead whoever edits them.

## What

- Remove "Deslizar" and its note. A stored "Deslizar" is read as "Esmaecer".
- Delete the unused strings from both catalogs. Mind the ids built from parts (`plugins-scene-*`, `plugins-look-*`).

## Done when

- A test fails on a catalog id that no code uses, with a short list of built ids.
- An old library with "Deslizar" stored opens.
- `scripts/check.sh` passes.

## Notes from implementation
