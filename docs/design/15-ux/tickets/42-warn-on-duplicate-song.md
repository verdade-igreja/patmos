# 42 Say when the song already exists

Status: open
Priority: P2
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

"Nova música" saves without looking for the same title (`app/new_song.rs`). Under pressure, volunteers paste a song that is already there, and the library fills with near copies.

## What

- When the title matches an existing song (accents and case ignored), a line appears in reserved space under the title: "Já existe: Casa aberta · Banda do Pátio", with "Usar essa" and "Salvar como versão".
- It never blocks saving: two songs can share a title.

## Done when

- Tests: match, no match, both actions, and nothing moves when the line appears.
- `scripts/check.sh` passes.

## Notes from implementation
