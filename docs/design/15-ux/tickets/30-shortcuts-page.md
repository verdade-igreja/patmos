# 30 One page with every shortcut

Status: open
Priority: P2
Size: M
Blocked by: 02, 03
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The keys are only in the README, and that is out of date: it says A toggles Auto, which is hidden, and it lists neither F1, F7, Alt + arrows, Enter nor Ctrl+F. In the app most keys are never shown.

## What

- "Ajuda ▸ Atalhos" in the menu, and F1 (ticket 02), opens a page in the centre: a keyboard drawing with the keys that work now, grouped as Slides, Tela, Procurar, Montar. It changes with a video live.
- "Imprimir ou salvar em PDF" is not needed. The page fits one screen, so a photo of it does the job.
- The page and the key handling read one table, so they cannot differ. Update the README from it.

## Done when

- A test: every key the app answers is in the table, and every row in the table is answered.
- The page fits without scrolling at 1280x680 in both languages.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
