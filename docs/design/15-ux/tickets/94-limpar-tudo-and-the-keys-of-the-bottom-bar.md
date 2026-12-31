# 94 "Limpar tudo", and the keys of the bottom bar on one side

Status: built
Priority: P2
Size: S
Blocked by: none
Design: go-ahead given by the owner on 2026-12-30, on the recommendations below

## Problem

Asked for by the owner, 2026-12-30, about the bar at the bottom:

- "Encerrar" needs a shortcut, and should be called "Limpar tudo". It is not "Esconder tudo", which is a toggle that hides things for a while: "Limpar" really takes them out.
- It should have another colour, maybe only on the word, "something more like orangish".
- "Esconder tudo" is the only one of the bar's shortcuts with its key on the wrong side.

Today "Encerrar" (`shortcut-reset`, `view/top_bar.rs`) is a word at the left end with no key. F2, F4, F5 and F6 stand before their words; F3 stands after its own.

## What

- "Encerrar" becomes **"Limpar tudo"** ("Clear all"), with a key and its key cap. What it does stays: the item, the background and the announcements leave the screen, and "Desfazer" puts them back ([02](02-f1-does-not-end-the-show.md)).
- Its word is orange (`theme.black_text`, orange 11, is in the palette). Not red, which is close and delete, nor amber, which is on air. The colour is always the same: it says what the button is, not a state.
- "Esconder tudo" has F3 before its word, like the others. It stays the larger button.
- Every text that says "encerrar" for this action changes with it: the notice after it, Ctrl/Cmd+K, the phone, GLOSSARY.md.

## Settled: the recommendations

1. **The key.** F1 used to do this and was taken off, because people press it for help. Recommended: **F8**. F2 to F7 are taken, and F8 is away from the ones pressed most. The other choice is Shift+F3, "the stronger F3", which is harder to press by accident and harder to find.
2. **Where it stands.** Recommended: at the left end, as now, with a little more room between it and "Esconder texto".
3. **Anterior and Próximo** also have their keys after the word. Recommended: leave them. They are the two large buttons of the right end, and the arrow points to where they go.
4. **"Limpar texto" and "Limpar fundo"** are names of other actions in the catalogs. Recommended: check where they still show; if one only hides, it must not be called "Limpar", or the word loses the meaning asked for here. Settle it with [15](15-one-name-for-black.md).

## Done when

- Tests: the key does it from both windows, and not while a text is typed in a field that takes that key; "Desfazer" brings all back; "Esconder tudo" still toggles; the bar keeps its rectangles in every state.
- Fit: no word is cut at 1280x680 and 960x510, in both languages.
- A search finds no "Encerrar" left for this action.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

"Limpar tudo" (F8, "Clear all") is the old Encerrar: its word is orange, with F8 before it and a little more room after it. F8 works from both windows and not while a text is typed. "Esconder tudo" has F3 before its word and is 136 wide instead of 148, so the bar still fits at 1280 and 960 with the new cap. With nothing on the output a second press keeps the "Desfazer" of the first. The notice says "Tudo saiu da tela".

"Limpar texto" and "Limpar fundo" were not renamed; settle them with 15.

Not checked: a real projector, Windows, a volunteer pressing F8.
