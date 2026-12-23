# 01 Design the Fundos panel, docked and expanded

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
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

- Header order: fold, "Fundos", Imagens / Vídeos / Animados, playlist, search, colour, rows ("1 linha
  ▾"), Novo fundo, expand. One line when docked, two lines when expanded (it is narrower).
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
- The PNGs are in `../reference/`, named `fundos-<state>-<lang>-<tag>.png`.
- `../notes.md` has every const with its value, the minimum heights of the centre and Programa, what
  each state means, and what stays open. Tickets 02 to 08 are corrected where the design differs.
- The English header fits at 1280×680.
- `scripts/check.sh` passes.

## Notes from implementation
