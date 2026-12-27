# 56 Prepare another run order while one is live

Status: open
Priority: P2
Size: L
Blocked by: 23
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Opening or creating a run order asks "Há algo ao vivo. Abrir outro roteiro encerra o que está ao vivo" (`setup-confirm-open-body`, `setup-confirm-create-body`). So during the morning's sermon, with one slide on the wall for forty minutes, nobody can build the evening's run order, or even look at last week's.

## What

- Opening another run order leaves the live item on the wall, with its background, clear flags and announcements. The question goes away.
- The left column shows the open run order. While the live one is another, a fixed row at its top says "No ar: Culto de domingo · Grande é o Senhor" in amber, and a click goes back to it.
- Anterior, Próximo, Preto, the phone and the right column keep driving what is live. A click on a slide of the other run order asks once, "Trocar o que está no ar?", since the two are easy to mix up.
- A new run order starts the same way, from Roteiros and from Emet (ticket 46).

## Done when

- Tests: open, create and edit another run order with a song, a deck and a video live: the output does not change by one frame.
- The phone goes on showing the live run order.
- After a crash, the live item is offered again (ticket 48), whichever run order was open.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
