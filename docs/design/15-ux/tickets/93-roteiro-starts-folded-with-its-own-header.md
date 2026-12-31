# 93 The roteiro starts folded, with its own small header

Status: built
Priority: P2
Size: M
Blocked by: none
Design: go-ahead given by the owner on 2026-12-30, on the recommendations below

## Problem

Asked for by the owner, 2026-12-30, about the left panel: "I want all items to be collapsed by default. I want a mini header as the first element […] the header should have a add new section button, which we will move from the top hamburger menu. [When a] section is collapsed, we can click on the entire row to uncollapse or collapse it back, not necessarily just on the arrow." And, the same day: a plus on the folded row, near the menu button, to add an item quickly; the section with something playing opens at first and can be folded again; an option in the roteiro's menu for auto collapse, where opening one section folds the one before.

Today every section starts open (`view/run_order.rs`: "A missing key is an open section"), so a full service is a long list. "Nova seção" is in the "⋯" at the top of the panel.

## What

- **Folded by default.** The sections of a roteiro start folded: only their headers show. What is opened or folded by hand is kept, as today.
- **A small header** is the first thing in the list, above the first section. It has a button that adds a section.
- **"Nova seção" moves there** and leaves the "⋯" of the panel. This changes ticket 76, which kept it in both. "Seção" in "Adicionar" stays, unless the owner says otherwise.
- **The whole row** of a section's header folds and unfolds it, not only the arrow. Its "+" and its "⋯" keep their own clicks.
- **"+" on a folded section**, beside its "⋯", adds an item to that section without opening it first. It has the entries of "Adicionar". An open section has its "Adicionar" row, so there the "+" is not drawn, and its room stays.
- **The section with something on air opens by itself**, once, at the moment it goes on air. The person can fold it again, and it stays folded; it then has the dot it has today.
- **One open at a time.** Opening a section folds the one that was open. The "⋯" of the roteiro has an option that turns this off, "Manter só uma seção aberta", on at first. Off, any number stay open. The choice is kept after a restart.

## Settled: the recommendations

1. An item goes on air while another section is open, with one open at a time. Recommended: the live one opens and the other folds, but never while a name is being typed or an item dragged; then it waits for that to end.
2. Items before the first section, which have no header to fold. Recommended: they stay in sight.
3. What else the small header has. Recommended: the word "Seções", "+ Seção", and nothing else. A button that opens all makes no sense while one is open at a time.
4. A new section, and one that just received an item. Recommended: open, so what was done is seen. With one open at a time, the other folds.
5. Roteiros that exist now: a section never touched has nothing stored, so it would start folded too. Recommended: yes, the same rule for all. The open ones that are stored stay open until the first one is opened by hand.
6. A double click on the name renames the section today. With the whole row folding on a click, it would fold and open again first. Recommended: renaming stays only in "⋯" (and the right click), and a double click does nothing more than two clicks.

## Notes for the build

- A click on the row also has to live with what the row does now: dragging it, Ctrl/Cmd and Shift+click to choose (72), the right click, and the name being typed. Only a plain click folds.
- ↑ and ↓ (82), "next item" and the search (79) can lead to an item in a folded section: that section opens.
- A locked roteiro folds and unfolds, and does not offer "+ Seção" or "+". The option stays usable.
- Going to the next item inside the section on air does not open it again: only another section going on air does.

## Done when

- Tests: a new roteiro is folded; a choice survives a restart; the option on and off, and after a restart; the live section opens once, is folded by hand and stays so through its next items; "+" on a folded section; the plain click on the whole row, and every other gesture on it as before; each answer of "To settle"; locked.
- No rectangle depends on hover or on what is live.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Built on the six recommendations. Sections start folded; a small header "Seções" + "+ Seção" is first in the list and "Nova seção" left the panel's "⋯", which has "Manter só uma seção aberta" (on at first, kept in the library's settings). The whole header row folds; a double click no longer renames. A folded section has a "+" beside its "⋯". The section on air opens once when it goes on air, and can be folded again. A new or revealed row opens its section.

Not checked: a real projector, Windows, a volunteer on a long roteiro.
