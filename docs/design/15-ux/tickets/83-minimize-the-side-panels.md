# 83 Minimize the left and the right panel

Status: built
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

The bars are `view/edge.rs`. They use the flags the menu Ver already had, so a church that hid a panel before now sees its bar. The left bar counts the checklist items left, with a green tick at zero, and shows no count while the run order is locked, when the checklist itself is hidden. Files dropped on the left bar go to the end of the last section, and the panel opens. The run order also opens when the library adds an item to it.

Look: `scripts/view-screenshots.sh ux-panels-built`, beside `../reference/ux-panels-*.png`. Differences from the reference: no small Programa window and no button for its place, which are ticket 84; the button in Programa's heading is the small size, so the picture stays where it was; the folded Fundos strip is 48 points, as built.
