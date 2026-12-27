# 61 A lyric fix being typed must not be lost

Status: built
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

Choosing another item, another slide, another pencil, "Mostrar agora", another run order or the timing recorder saves the open edit first, the way "Salvar" does. An empty or unchanged text writes nothing and the box closes. A click on the item already open, or on the pencil of the slide being edited, leaves the box as it is.

When a longer or shorter text changes how many slides the section has, the click still lands on the slide the operator chose, not on its old number.

If the edit cannot be saved, it stays open, the notice says why and the choice is not followed. The exception is an item the phone or the section autoplay puts on air: the output does not wait for a draft on the operator's screen, so it is saved when it can be and closed either way.

An edit made after "Mostrar agora" on another version of a song now writes that version. Before, it wrote the text over the song's first version.

Checked by test: another row, the same row, another pencil, the same pencil, another slide put on air, an unchanged edit, an edit that cannot be saved, the live slide changing only when its own text did, and an edit on the second version. Not checked: a real projector, Windows, Mac.
