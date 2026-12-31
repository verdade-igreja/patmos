# 84 Programa as a mini window, or under the roteiro

Status: open
Priority: P2
Size: L
Blocked by: 83
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-panels-*.png`

## Problem

Asked for by the owner, 2026-12-27: "let the 'programa' preview be a floating mini window; let the programa mini window be moved into the left panel (below roteiro, above checklist)."

Programa, the picture of what the church sees, lives only at the top of the right panel. With that panel minimized (ticket 83) the operator can no longer see what is on air.

## What

Programa has three places, and the operator moves it between them:

1. **In the right panel**, as today. It stays the default.
2. **Floating**, a mini window over Patmos. It can be dragged by its header and resized, always 16:9, and never leaves the window. It opens in the bottom right corner of the centre, and remembers its place and size. A smaller Patmos window pushes it back in.
3. **In the left panel**, under the roteiro and above the checklist, as wide as the panel. The roteiro gives the height and scrolls.

- A small button in Programa's header lists the three places. The floating window can also be dragged onto either panel, which lights up where it would land.
- With the right panel minimized, Programa floats if it was in there, and goes back when the panel opens. That way what is on air is always in sight. Closing the floating window is possible, and the "no ar" mark stays in the top bar.
- It is the same picture and the same marks everywhere: the amber edge, black, frozen, "Projeção desligada". No second render of the output (docs/speed.md).
- It never covers a dialog, a menu or the notice bar, and it takes no key.
- The rest of the right panel (Próximo and the live rows) stays where it is.
- The place is kept when Patmos opens again.

## Questions for the owner, with the draft

- Is the mini window inside Patmos, or a window of its own that can go on another screen? Recommended: inside Patmos. A second window can end up on the projector.
- When the right panel is minimized, should Programa start floating by itself, as above? Recommended: yes.

## Answers from the owner, 2026-12-27

The recommendations were accepted with the drafts:

- The mini window stays inside Patmos.
- With the right panel minimized, Programa floats by itself.

## Done when

- The draft is approved and its PNGs are the reference.
- Tests: each move, by button and by drag; the size and the edges; a window made smaller; a restart; the right panel minimized and opened; the left panel minimized with Programa in it.
- One frame of the operator window costs no more than today with Programa floating over a live video; the measure is in the notes.
- 1920x1080, 1280x680 and 960x510, in both languages; screenshots compared with the reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

Status stays open for one thing only: the frame cost with the window floating over a live video was not measured on a real screen (the build agent may not open a window).

- Programa is drawn by the same code in the three places, so the marks are the same and the output is rendered once. The floating window is painted after the centre's own pictures.
- The place button is in Programa's header. Choosing a minimized panel opens it.
- Closing the window puts Programa back in the right panel. With that panel minimized it stays closed until a panel is minimized or opened again.
- "Under the run order" with the left panel minimized floats, as for the right one.
- The place and the window's position and width are saved; a drag saves when it ends.
- A notice or a progress bar pushes the window up while it shows.

Differences from the reference PNGs:

- The window and the slot under the roteiro keep Programa's info row (Fundo, Congelado, Auto), so they are a little taller.
- The window's picture has the hairline border and the grip sits under it, at the bottom right.
- The reference's song and menu positions differ from the screenshot fixture.

Measure: headless release build, the floating window's own interface code takes about 0.4 ms a frame, most of it the same Programa drawing the right panel already does. The video is still one textured rectangle. GPU time was not measured.

Screenshots: `scripts/view-screenshots.sh ux-programa-built <folder>` (the picture there is a stand-in).

