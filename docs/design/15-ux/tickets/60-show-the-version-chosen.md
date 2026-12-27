# 60 "Mostrar agora" must show the version chosen

Status: open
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
