# 16 Label the locks and show undo

Status: done (2026-12-24).
Blocked by: 10

## Problem

Found looking at the 10 screenshots. The three locks are identical padlocks with nothing saying which keeps
movement, colours or settings, and a draw or a ready look can only be taken back with Ctrl+Z.

## What

- A row under Modelos… and Sortear: "Travar" and three toggles named Movimento, Cores and Ajustes, each
  with its padlock.
- "Desfazer" at the right of the Sortear row, dimmed when there is nothing to take back. Ctrl+Z stays.

## Done when

- A view test clicks Desfazer after a draw and gets the undo intent; dimmed it gives none.
- Fit at 1280×680 and 960×510 in pt-BR and en, on the three tabs.
- The screenshots show the two rows and nothing below is pushed out.
- `scripts/check.sh` passes.
