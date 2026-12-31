# 19 "Mostrar agora" for media and decks too

Status: built
Priority: P2
Size: M
Blocked by: 59
Design: none needed; words, behaviour or an existing widget

## Problem

A song can be opened without joining the run order. An image, a video or a deck cannot: `library_plain` does nothing on Slides, and on Mídia the button is "Usar como fundo". A photo someone hands over during the service has to be added first. With the run order locked it cannot be shown at all.

## What

- Mídia and Slides get "Mostrar agora": it opens the item in the centre, marked "Fora do roteiro", with nothing on air yet. It works while the run order is locked.
- "Usar como fundo" moves to the tile's right-click menu, where it already is, and to the "⋯".
- The header of an item outside the run order has "Adicionar em <seção>".

## Done when

- Tests for an image, a video and a deck, with the run order locked and unlocked.
- Leaving the item adds nothing to the run order.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- "Mostrar agora" is the foot's plain action in Músicas, Mídia, Slides and Tudo (Ctrl/Cmd+Enter too). "Usar como fundo" is only on the tile's menu.
- What opens this way is a row that exists only in memory (`app/outside.rs`): it is never stored, is not offered again after a crash, and is gone at the next start. Its video end, volume, deck time, loop and fit can be changed while it is open. Changing a deck's images or name asks to add it to the run order first.
- The viewer's title says "Fora do roteiro · <name>", and so does Programa once it is on air.
- "Adicionar em <seção>" is a button on the centre header, for files, decks and songs opened outside the run order. It is off while the run order is locked. It uses the section chosen in the library. If what was opened is on air, the air is left as it is and the centre stays on it.
