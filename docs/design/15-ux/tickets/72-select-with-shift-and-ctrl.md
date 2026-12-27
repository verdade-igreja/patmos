# 72 Select several items with Shift and Ctrl, as in any app

Status: built
Priority: P2
Size: M
Blocked by: 04, 18, 71
Design: none needed; words, behaviour or an existing widget

## Problem

Asked for by the owner, 2026-12-27: "allow using shift and ctrl to select items as any app".

Mídia, Fundos and the images of a deck already take Shift and Ctrl/Cmd (`patmos_core::pick`). The rest does not:

- In the run order a row can only be opened, one at a time. Removing or moving five items is five times the work.
- In Músicas a click opens a song and marks it, and a second click unmarks it. In Slides a click marks or unmarks. Shift and Ctrl do nothing.

## What

One rule in every list, the one Mídia uses:

- A click chooses that row alone. Ctrl/Cmd+click adds or takes out one row. Shift+click chooses from the last one clicked through this one. Ctrl/Cmd+A chooses all, when the list was the last thing clicked. A click on nothing, or Esc, goes back to one.
- **Run order.** Ctrl/Cmd+click and Shift+click never open an item or change the output: only the plain click does, as today. Section headers can be chosen too.
  - With several chosen, "Remover" (and Delete), Subir, Descer, Ctrl/Cmd+↑/↓ and dragging act on all of them, kept in order. The right-click menu says how many ("Remover 3 itens") and hides what works on one only.
  - Each is one step for "Desfazer". Removing asks first only when one of them is on air. Locked, everything is refused as today.
- **Músicas and Slides.** The rows chosen are the ones "Adicionar" adds, in list order. The song shown at the side is the last one clicked. A click on a row already chosen no longer unmarks it: Ctrl/Cmd+click does.
- Chosen rows are blue, like the tiles of Mídia. Amber stays for what is live. No row changes size.

## Done when

- Tests for each list: click, Ctrl, Shift both ways, Ctrl+A, and a chosen row that disappears.
- Run order: Ctrl and Shift clicks leave the output and the open item alone, with "Publicar com um clique" on and off; removing and moving several, apart and together, across a section, with one undo.
- `scripts/check.sh` passes.

## Notes from implementation

Run order: `view/run_order/many.rs` moves several rows, with one write and one undo. Only the chosen rows are blue while there are several. Letting go of the row that had the keyboard hands it to another chosen one, so Delete never takes the row just let go. With several chosen the menu has only Subir, Descer and "Remover N itens". Locked, Ctrl and Shift clicks do nothing.

Músicas, Slides and Mídia take the same clicks and Ctrl/Cmd+A.
