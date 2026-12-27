# 46 Start from an Emet service where run orders are made

Status: open
Priority: P2
Size: L
Blocked by: 23, 39, 62
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Bringing Sunday's service from Emet is the fastest way to a full run order, yet it is in Configurações ▸ Emet, among the network settings. Someone who opens Roteiros to make one sees no sign of it.

At 1280x680 the line that explains the two buttons is cut: "Traz as letras, a mí…".

## What

- When Emet is connected, Roteiros shows its coming services as start cards in their own row, "Do Emet". Choosing one and "Criar roteiro" does what "Usar este culto" does after ticket 62, with the progress in the same place.
- A service already brought in says "já no Patmos" and offers "Atualizar", which says what will change before it changes.
- Patmos remembers which run order came from which service. No such link is stored today.
- Configurações ▸ Emet keeps only the connection.

## Done when

- Tests: connected, not connected (no row), offline (last list, dimmed, with the reason), already brought in.
- Updating keeps the order and items the operator changed in Patmos.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
