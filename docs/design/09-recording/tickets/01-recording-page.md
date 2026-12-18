# 09/01 — The Gravar tempos page

Status: done (2026-12-18).

Build the recording view from `wire-recording` as [the notes](../notes.md) describe:
`crates/patmos/src/app/view/recording.rs`, with the title from `app/recording.rs`.

## Done when

- The screenshots `today-panels` state `recording` match the wireframe (reference PNGs in
  `../reference/`).
- Every button gives its intent; the modes are off while a line is open.
- The modes, Desfazer, Cancelar, Concluir and the row menus keep their rectangles in every phase,
  and Começar and Marcar a linha share one place (`the_buttons_keep_their_place_in_every_phase`).

## Notes from implementation

- The shell's design harness still draws the old top bar and the Fundos strip under the page;
  that belongs to part 01, not to this page.
- The kit key cap only fits short keys ("Esc"), so the page paints its own "Espaço" cap.
