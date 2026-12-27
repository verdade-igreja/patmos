# 74 A "Voltar" that stands out

Status: built
Priority: P2
Size: S
Blocked by: none
Design: direct

## Problem

Asked for by the owner, 2026-12-27: "can we give some highlight to the 'voltar' button?"

"Voltar" is the way out of every page (`view/page.rs`, `frame_with`), and it is a ghost button: no fill and no border, so it reads as a word beside the title. Someone lost in a page does not see how to leave.

## What

- "Voltar" is a filled button (`Variant::Secondary`) with its caret, on every page.
- It carries the key cap "Esc", which does the same thing.
- Not blue: blue is the page's one main action, and leaving is not it.
- The "Voltar" inside Fundo (`view/fundo.rs`) looks the same.
- The title starts at the same place on every page, right of the button.

## Done when

- A test: the button and the title keep their places whatever the page, and the label and the cap fit in both languages at every size.
- Look: `scripts/view-screenshots.sh` PNGs of the pages before and after, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Every page, Modelos and the editor in Configurações have it filled, with the caret and "Esc". The editor's own says "Fundos", because it goes to that list and stands right under the page's "Voltar".
