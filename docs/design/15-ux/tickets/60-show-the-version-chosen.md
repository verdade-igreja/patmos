# 60 "Mostrar agora" must show the version chosen

Status: built
Priority: P1
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

In Biblioteca, "Mostrar agora" opens the version being looked at (`library_plain`, `app/library_panel.rs`). The click that puts it on air adds the song without its version (`add_item`, `app/slide_list.rs`), and `go_live` loads the first one. The congregation gets other words than the operator just read.

## What

- The version travels with the choice: the item is added with `add_item_version`, and the slide clicked is the slide shown.

## Done when

- Tests: a song with two versions, the second chosen, by "Mostrar agora" and a click: the output shows the second version's text, and the run-order row keeps it.
- A song with one version works as today.
- `scripts/check.sh` passes.

## Notes from implementation

"Mostrar agora" still opens the version being looked at. The click that puts that song on air now adds it with `add_item_version`, so the run-order row keeps that version and `go_live` loads it. The looked-at version is kept after the library closes, because the next frame would otherwise drop `looking`. A song with one version still goes live as today.

Checked by test: two versions, the second chosen, "Mostrar agora" and a click: the output shows the second version's text and the row keeps it; one version still goes live. `scripts/check.sh`.

Not checked: a real projector, Windows, Mac, a click in a live window.

The version is remembered together with its song, so it is never used for another one, and it is forgotten when that version is deleted.
