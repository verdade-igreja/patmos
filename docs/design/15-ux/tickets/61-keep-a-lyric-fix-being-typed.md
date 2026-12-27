# 61 A lyric fix being typed must not be lost

Status: open
Priority: P1
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

While a slide's text is being edited, a click on another run-order row or on another slide's pencil drops what was typed, with no word (`select_item`, `app/sidebar.rs`; `load_song`, `app/mod.rs`; `begin_slide_edit`, `app/slide_list.rs`). This is task 6, done live and in a hurry.

## What

- Leaving the edit by choosing another item or another slide saves it, as the "Salvar" button does. Esc and "Cancelar" still drop it.
- If it cannot be saved, the edit stays open and the notice says why. The choice is not followed.

## Done when

- Tests: another row, another pencil, another slide put on air, the same item again; an edit without changes writes nothing.
- The live slide changes only when its own text changed.
- `scripts/check.sh` passes.

## Notes from implementation
