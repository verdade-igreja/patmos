# 80 A folded Fundos strip shows only its title and expand

Status: built
Priority: P2
Size: S
Blocked by: none
Design: direct

## Problem

Asked for by the owner, 2026-12-27: "when the bottom fundos panel is minimized, all the controls should get hidden, just the label title remains." And then: "and the expand icon button remains too."

Folded, the strip still draws its whole header (`header` in `view/backgrounds.rs`): the kinds, the playlist, search, colour, rows and "Novo fundo". They act on tiles that nobody can see, and they fill a bar that was folded to get it out of the way.

## What

- Folded, the strip shows the caret, "Fundos" and the expand button, nothing else. The caret stays because it is what opens the strip again. Expand opens the strip at its expanded size.
- A click anywhere else on the folded bar opens the strip, not only on the caret.
- The caret, the title and the expand button stay exactly where they are when the strip is open. The bar keeps its folded height.
- Opened again, the strip has the same kind, playlist, search text and number of rows as before.
- Folding closes any menu of the strip that is open, and the search field loses the keyboard, so no key goes to a control that is not on screen.
- What is on air does not change.

## Done when

- Tests: folded, `Out.controls` holds only the fold and expand controls, in both languages at 1920×1080 and 1280×680; a click on the empty part of the bar opens the strip; expand on the folded bar opens the strip expanded; the caret, title and expand button have the same rectangle folded and open; the search text and the kind are kept; an open menu is closed by folding.
- Look: `scripts/view-screenshots.sh` PNGs before and after, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Folded, only the caret, the title and the expand button are drawn, in the same places as open. The rest of the bar opens the strip.
