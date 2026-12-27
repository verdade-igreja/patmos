# 86 Fit one image, the selected images, or the whole deck

Status: built
Priority: P2
Size: M
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-fit-*.png`

## Problem

Asked for by the owner, 2026-12-27: "ajustar imagens should be per image/item in the deck, or for the whole deck, or for the selected item."

How an image fills the screen (Preencher, Ajustar, Esticar, Original) can be changed for a deck only in the "⋯" menu of its run-order row, under "Encaixe do arquivo":

- It changes the images selected in the deck, or all of them when none is selected. The menu does not say which of the two it will do.
- The images themselves have no such choice in their own menu.
- The fit belongs to the file (`media.encaixe`), so changing it in one deck also changes the same file in other decks, as an item alone, and as a background.

## What

- **One image:** right click on a card of the deck, "Ajustar imagem", the four choices. It changes that card only. On a card that is one of several selected, it says "Ajustar 3 imagens" and changes those.
- **Selected images, or the whole deck:** an "Ajustar" button in the deck's header, with the four choices. Its first line says what it changes: "Todas as 8 imagens" or "3 imagens selecionadas". With a selection, "Todas as 8 imagens" can still be picked there.
- **Run-order row:** the "⋯" of a deck always means the whole deck, "Ajustar todas as imagens". It no longer follows a selection the operator may not see.
- The tick shows the fit in use. Images that differ show none, and the menu says "Várias".
- A new image in a deck takes the deck's fit when all its images share one, else Ajustar.
- The fit belongs to the image in that deck. The same file in another deck, alone in the roteiro, or as a background keeps its own.
- A live image changes at once on the projector, as today. Each change is one step for "Desfazer", also for the whole deck.

## How

- `deck_slides` gets an `encaixe`. The migration copies each file's fit, so no deck looks different after the update.
- `write_encaixe` and `write_item_encaixe` (`app/viewer.rs`) become one command with an explicit target: these slides of this deck, or all of them. Media and background keep `media.encaixe`.

## Question for the owner, with the draft

- Is the fit kept per deck, as above, or shared by every place that uses the file, as today? Recommended: per deck. Else fitting one image in a deck can change a background.

## Answers from the owner, 2026-12-27

The recommendations were accepted with the drafts:

- The fit is kept per deck.

## Done when

- The draft is approved and its PNGs are the reference.
- Tests: one card, several selected, a right click outside the selection, the whole deck with a selection present, the run-order row, a new image; the same file in two decks and as a background; undo of each; the live image; the same image twice in one deck.
- The migration is tested with a library of the version before: every deck looks the same.
- 1920x1080 and 1280x680, in both languages; screenshots compared with the reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Built 2026-12-27.

- `deck_slides.encaixe` (migration 22) starts as each file's fit. `Library::set_deck_fit` takes the slides by index, or none for the whole deck; `PatmosApp::fit_deck` is the only command that calls it. It works in Rodar too: the picture on the wall is what needs it.
- The fit travels with the picture (`OutputState::DeckImage { key, encaixe }`), so two decks can show one file differently, and Congelar holds the fit with the picture.
- A deck used by another run order offers "Só neste roteiro" after a change, like a rename or a removed image.
- A file chosen in the library or in Fundos no longer marks the same image of the open deck as chosen.
- Fixed on the way: an image alone on air left the projector when any deck was edited.

Differences from the reference (`ux-fit-built`, 1920x1080, 1280x680 and 960x510, both languages):

- "Ajustar" sits before "Publicar com um clique", which the draft did not draw. There is no "Imagens" button: the dashed "Adicionar imagens" tile is still the way to add.
- The two rows that say what is changed are ticked, as in every other menu, in place of the round marks.
- The menus are 264 wide, not 232, for "Ajustar todas as imagens" with the fit beside it.
- In the row's menu the four choices are a submenu, as for a video or an image.
- The card's menu keeps the words "Remover imagem". Its submenu is tested, not pictured: it opens only under a pointer.
- New: the cards show the crop, stretch or real size the screen shows.

Not checked: a real projector.
