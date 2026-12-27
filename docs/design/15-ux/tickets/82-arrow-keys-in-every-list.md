# 82 Arrow keys move through every list

Status: built
Priority: P2
Size: M
Blocked by: 17, 72
Design: none needed; words, behaviour or an existing widget

## Problem

Asked for by the owner, 2026-12-27: "on all items, let navigate using keyboard arrows, like the fundos we have in the bottom panel."

In Fundos the arrows step from tile to tile, because egui moves the focus between widgets. Nothing in Patmos defines it, so in other lists the same key goes to a button, to a menu "⋯" or nowhere. The library has ↑/↓ from its search field only (ticket 17). The run order has none.

← and → alone are already taken: they change the slide on air, and seek a live video (`key_action`, `app/keys.rs`), and are eaten before any list sees them.

## What

One rule for the run order, Biblioteca (Músicas, Slides, Mídia, Anúncios), the slides in the centre, Fundos and the lists in pages:

- ↑ and ↓ go to the row above and below, and in a grid to the tile above and below. The list scrolls to keep it in view. At an end they stay there. They go to the rows only, never to a button or "⋯" inside a row.
- The arrows act on the list used last, by a click or by Tab. Its current row has the focus ring.
- **They never change the output**, also with "Publicar com um clique" on. Moving in the run order chooses the row; Enter does what a double click does there. In the other lists Enter is the list's own action ("Adicionar", "Usar").
- **← and → keep changing the slide on air.** In a grid they move from tile to tile only after ↑, ↓ or Tab has entered it. A mouse click on a tile is not enough: whoever clicks a background and then presses → expects the next slide. Esc, or a click elsewhere, gives them back.
- Shift + arrow extends the choice, in the lists that take several (ticket 72). Ctrl/Cmd + ↑/↓ still moves the row, Alt + ↑/↓ and Page Up/Down still move the live song.
- In a section header, ↑/↓ pass through it; Enter folds and unfolds it.
- A text field keeps its arrows, except the search fields, which hand ↑/↓ to their list as in ticket 17.

## Question for the owner

- ← and → inside a grid, as above? Recommended, because the other way a key that always changed the slide would sometimes not.

## Answers from the owner, 2026-12-27

The recommendations were accepted with the drafts:

- ← and → keep changing the slide on air, and move in a grid only after ↑, ↓ or Tab entered it.

## Done when

- Tests for each list: up, down, both ends, a folded section, a filtered list; a grid with an incomplete last row.
- Tests that no arrow changes the output in any list, with "Publicar com um clique" on and off, and that ← and → reach the slide after a click on a background.
- Holding an arrow repeats, at 5,000 songs, without a slow frame (docs/speed.md).
- `scripts/check.sh` passes.

## Notes from implementation

- One helper in the kit, `patmos_kit::arrows`. The app calls `take` before it reads its own keys, and each list calls `moved` and `row`.
- Lists: the run order, Biblioteca (all tabs, "Tudo" too), the slides of a song and of a deck, Fundos (tiles and looks), and in pages: Roteiros, the templates, the songs of the song editor, the arrangement of a song, the looks and models of Fundo animado.
- What an arrow does to the row: in the run order and Biblioteca it chooses it, which opens no item of the run order. In the slides and Fundos it moves only the focus ring, because choosing there can reach the projection. Locked, the run order moves only the ring too.
- Enter: the run order and the slides, what a double click does (on the slide that is on air, a click: it does not start again); Biblioteca, "Adicionar"; Fundos, uses it; a section header, folds or unfolds. A held Enter does it once.
- **← or → after a mouse click in a grid also takes the keyboard off the tile.** The slides are what is used from then on, so the next Enter is theirs, as it was before. Otherwise that Enter would put the clicked slide or fundo back on air.
- Before, ← and → changed the slide and also moved egui's focus to a button beside. They no longer do.
- A section header can have the keyboard by Tab too, also with the run order locked.
- In Fundos, ↓ in the search goes to the first tile found.
- A row that has the keyboard keeps it when it is scrolled out of sight; the next arrow scrolls back to it.
- Not done: chips in one line (the models of Aparência do texto) and settings, which are choices and not lists.
- Not tried by hand on Windows or a Mac.
- Release build, 5,000 songs: a held arrow in Músicas takes 1.8 ms a step.
