# 49 An urgent announcement in seconds

Status: open
Priority: P2
Size: M
Blocked by: 15, 19
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

"O carro placa ABC está bloqueando a saída" is a normal request in a service. Today: Biblioteca ▸ Anúncios, new, text, add to the run order, go to the run order, open it, put it on air ("Vai ao ar pelo roteiro. F6 tira todos."). With the run order locked it cannot be added. The time without an end is shown only as "∞".

## What

- The Anúncios tab gets "Pôr no ar" for the chosen announcement, and "Tirar do ar" while it is on. It does not join the run order, and it works while the run order is locked.
- A new announcement starts with the text field focused. Its name is the first words of the text until someone changes it.
- "∞" becomes "Até tirar".

## Done when

- From Ctrl+F on the main screen to the wall in at most four actions plus the typing. The path is written here.
- Tests: locked run order, two announcements on at once, F6 takes both off.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
