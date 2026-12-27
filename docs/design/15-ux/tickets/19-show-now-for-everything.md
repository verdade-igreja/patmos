# 19 "Mostrar agora" for media and decks too

Status: open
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
