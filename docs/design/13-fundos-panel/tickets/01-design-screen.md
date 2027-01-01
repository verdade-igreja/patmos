# 01 Design the Fundos panel, docked and expanded

Status: done. Superseded by the owner's "build all tickets" (2026-12-24); tickets 02 to 09 are built.
Blocked by: none, except Gustavo's go
Suggested model: Opus, with Gustavo approving
Design: this ticket makes it; decisions in ../notes.md

## What

Draw the reworked Fundos panel as a design screen and get Gustavo's approval, as
[plan.md](../../plan.md) asks. No product view changes here.

- Screen `fundos` in `crates/patmos/src/app/design/fundos.rs`, registered in `design/mod.rs`. Start
  from today's fixture in `design/today_panels.rs` (`fundos_animados`). Draft layout code goes in a
  `view/fundos_design.rs`, written to move into the real view later.
- Before drawing, critique today's strip with the walk in [principles.md](../../principles.md).
- States: docked with 1, 2 and 4 rows; expanded; search with results; search with none; Animados; a
  page open (the strip is hidden, the right column is full height).
- Frames `1080` (1920×1080) and `680` (1280×680), in pt-BR and en.

Decided, draw it this way:

- Header order: fold, "Fundos", Imagens / Vídeos / Animados / Gerados, playlist, search, colour, rows ("1 linha
  ▾"), Novo fundo, expand. One line when docked, two lines when expanded (it is narrower).
- A `gerados` state: the fourth tab, about 12 generated stills. The four-tab header fits at 1280×680.
- The strip runs from the roteiro column to the window's right edge. Programa keeps its size and
  place; only the live rows under it lose height.
- Whole 16:9 tiles in rows; up and down arrows in a column on the right; a horizontal position bar
  under the tiles. Drag the bar, click an arrow or turn the wheel: one shared position, one row a step.
- Gustavo's "horizontal slider" can be read two ways. Draw the position bar (the default) as
  `fundos-a` and a tile-size slider as `fundos-b`, and let him pick.

Numbers to confirm. They are arithmetic from the code, not measured:

- The strip is 1028 wide at 1280×680 (724 today). The one-line header needs about 1000 of the 1004
  points inside it, so the English labels may not fit.
- About 5 whole tiles a row at 1280 and 8 at 1920, after the arrow column.
- Each extra row costs about 120 points and the bar about 16, so one row is about 192 tall (176
  today). A 1280×680 window should fit 2 rows.

Ask Gustavo at the review: after "Novo fundo" from Imagens or Vídeos, does saving stay on that tab
(proposed) or switch to Animados?

## Done when

- Gustavo approved the screen and picked `a` or `b`.
- The PNGs are in `../reference/`, named `fundos-a-<state>-<lang>-<tag>.png` and
  `fundos-b-<state>-<lang>-<tag>.png`.
- `../notes.md` has every const with its value, the minimum heights of the centre and Programa, what
  each state means, and what stays open. Tickets 02 to 08 are corrected where the design differs.
- The English header fits at 1280×680.
- `scripts/check.sh` passes.

## Notes from implementation

Drawn 2026-12-24. Status is waiting for Gustavo; the PNGs are not approved.

- Screens `fundos-a` and `fundos-b`, 9 states × 2 frames × 2 languages = 72 PNGs in `../reference/`.
- After "Novo fundo" from Imagens or Vídeos, the drawings assume saving stays on that tab.
- Four-tab header fits at 1280×680 in pt-BR and en. Strip is 1028 wide. 5 tiles a row at 1280, 8 at 1920.
- `gerados` shows 12 dark stills. "Noite" / "Night" is on air. Playlist shows on that tab.
- Strip heights: 202 / 330 / 586. 1280×680 fits 2 rows. `docked-4` at 680 shows 2 rows and keeps
  the button "4 linhas" / "4 rows".
- `fundos-b` paints a slim slider; the kit slider is 32 tall.
- Expand/collapse icons were added to the kit so the drawings can show them. Ticket 04 still owns
  the gallery and the tests.
- Search, colour, rows and the empty message are fixture strings; product tickets add the i18n keys.
- Ticket 09 still paints and ships the stills. The `gerados` drawings are the design for that tab.
