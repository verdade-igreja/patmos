# 28 Say when an edit changes the wall

Status: built
Priority: P2
Size: S
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Aparência da letra and the song page save by themselves and the live output follows at once. Dragging "Tamanho" to try something resizes the text in front of the audience. That is useful for a quick fix, but nothing says it is happening ("Visible modes").

## What

- When the look or the song being edited is on air, the page's header carries the amber tag "No ar: muda na tela da igreja".
- In Aparência da letra a switch beside it, "Mudar só quando eu terminar", holds the live output on the old look until "Pronto". Off by default, and forgotten when the page closes.

## Done when

- Tests: the tag for a look used by the live item, directly and through the run order; the held output changes once, on "Pronto".
- Ctrl+Z still works in both modes.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

No harness draft was made first: the owner said to decide and keep going.

- The amber tag is in the page's foot, where "Salvo" stands, not in the header: at 960x510 the header cannot hold the title, the tag and the switch.
- The switch "Mudar só quando eu terminar" stands beside "Pronto", only while the look is on air (or while it is on). Its place is kept, so nothing moves. While held the tag says "No ar: muda em \"Pronto\"".
- Held covers every saved model until the page closes ("Pronto", "Voltar", Esc): choosing another model while holding does not let the first one through early. The library is written as usual; only the output (and the operator's slide list) keeps the old look.
- On air means a song's text is on the output with that look, through the item, the song's model or the run order.
- The song page shows the tag when the version on the page is the one on air. It has no switch.
