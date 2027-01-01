# 04 Design the fuller editor

Status: done. Superseded by the owner's "build all tickets" (2026-12-24); tickets 06 to 13 are built.
Blocked by: none, except Gustavo's go
Suggested model: Opus, with Gustavo approving
Design: this ticket makes it; decisions in ../notes.md

## What

Draw the new editor as a design screen and get Gustavo's approval, as [plan.md](../../plan.md) asks. No
product view changes here.

- Screen `fundo-editor` in `crates/patmos/src/app/design/fundo_editor.rs`, registered in `design/mod.rs`.
  Start from today's editor (`editor` in `view/fundo.rs`) and the `fundo-sheet` state of `today-panels`.
  Critique it first with the walk in [principles.md](../../principles.md).
- States: Básico; Cores; Camadas with 1 and with 3 movements; Modelos; the colour picker open; export.
- Frames `1080` and `680`, pt-BR and en. Nothing scrolls except the grid in Modelos.

Decided, draw it this way:

- Large preview on the left in the projector's shape, with a switch for sample lyrics. Three tabs on the
  right, so a volunteer can stay on the first:
  - **Básico:** movement with previous / next arrows, brightness, speed, dark edges (vignette),
    smoothing of colour bands (dither), name.
  - **Cores:** the 16 schemes, background colour and three lights.
  - **Camadas:** the 1 to 3 movements; pick one and change only that one: strength, zoom, variation, hue,
    saturation, speed.
- **Modelos…** opens the ready looks as pictures, with search. **Sortear** makes a random look, with three
  locks: movement, colours, settings.
- Typed BPM and beats per cycle sit with speed. Export opens size, frame rate and format.
- Bottom row as today: Exportar vídeo…, Salvar como novo, Salvar, Usar agora.
- The quick panel does not change.

Ask Gustavo at the review:

- The names of the 136 looks are English in church-backdrop ("Envio · Deep Clouds", "Joy · Rainbow Glass").
  Translate them, or keep them? Proposed: build pt-BR names from the movement and the colour scheme.
- "Tap = 1" (ticket 12) restarts the cycle in the preview only. Should it reach the projector too?
  Proposed: no.

## Done when

- Gustavo approved the screen. Its PNGs are in `../reference/`, named
  `fundo-editor-<state>-<lang>-<tag>.png`.
- `../notes.md` has every const with its value, his answers, and what stays open. Tickets 05 to 13 are
  corrected where the design differs.
- `docs/design/11-plugins/notes.md`, which says vignette, zoom, grain and overlays stay out of the editor,
  points here.
- `scripts/check.sh` passes.

## Notes from implementation

Drawn 2026-12-24. Gustavo has not approved the screen.

- Critique: [../critique.md](../critique.md). Screen `fundo-editor`; 28 PNGs in `../reference/`.
- Proposed defaults, not his answers: pt-BR look names from movement and colour scheme; "Tap = 1"
  restarts the preview only. Both stay **open** in `../notes.md`.
- Choices the ticket did not decide: `COL_W` 420; Cores scheme rows `SCHEME_H` 24 with no gap so
  Luz 3 fits at 1280×680; picker card over the preview; Modelos `TILE_MIN_W` 240 (four columns at
  680); export card sizes Full HD, 4K, HD, Projetor.
- Slider rows and the colour picker are stand-ins until ticket 05.
- Product views were not changed.
