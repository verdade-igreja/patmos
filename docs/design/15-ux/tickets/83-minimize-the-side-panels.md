# 83 Minimize the left and the right panel

Status: open
Priority: P2
Size: M
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-panels-*.png`

## Problem

Asked for by the owner, 2026-12-27: "let us minimize the left panel (roteiro); let us minimize the right panel."

Both can be hidden today, but only from the menu Ver ("Painel" and "Ao vivo"), whose names do not say which panel they mean. Nothing on the panel itself does it, and once hidden, nothing on the screen says how to bring it back. Fundos already folds from its own header.

## What

- The roteiro and the right panel each get a small button in their header that minimizes them.
- Minimized, a panel is a narrow bar at its edge with a button to open it again and its name. The centre takes the room. A click anywhere on the bar opens it.
- The bar keeps what must never be out of sight. On the right, the amber edge while something is on air. On the left, how many checklist items are left, if there is a checklist.
- The choice is kept when Patmos opens again. It uses the flags that exist (`Visibility::panel` and `live_monitor`, `view/shell.rs`), so the menu Ver does the same thing. Its entries are named after the panels: "Roteiro" and "Programa".
- Minimizing never changes the output, the open item or what the library adds to.
- What needs a panel opens it: dropping files on the minimized roteiro, or "Adicionar" from the library, shows where the item went.
- In a small window the two bars fit too.

The draft shows each panel minimized, both, and both with Fundos folded, on air and off.

## Done when

- The draft is approved and its PNGs are the reference.
- Tests: each panel, both, kept after a restart; the menu Ver and the button agree; the bar's rectangle does not depend on what is on air; nothing changes on the output.
- 1920x1080, 1280x680 and 960x510, in both languages; screenshots compared with the reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
