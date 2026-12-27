# 79 Search anything, from anywhere

Status: open
Priority: P1
Size: L
Blocked by: 16, 17, 18, 75
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-search-*.png`

## Problem

Asked for by the owner, 2026-12-27: "the library should search anything, it will still allow filtering the search by músicas, slides, mídia, avisos. Command+K should have a global search that searches anything."

The library has four tabs and each one searches only itself; Anúncios has no search. Someone who does not know if "Ceia" is a song, a deck or a picture looks in up to four places. And the search is only in the library page: with another page open, it takes a click or Ctrl/Cmd+F to get there.

## What

**In the library**
- One search field above the tabs. The first tab is "Tudo", then Músicas, Slides, Mídia and Anúncios: the tabs filter what was found, and changing the tab keeps the text.
- "Tudo" groups the results by kind, the best few of each, with "Ver todas" to go to that tab.
- Shift and Ctrl (72) choose across kinds in "Tudo", and "Adicionar" adds them in the order shown.

**Ctrl/Cmd+K, from any screen**
- Opens a search over whatever is open, with the field focused. Esc closes it and leaves everything as it was.
- Finds songs (title, artist, lyrics), decks, media, announcements, the items of the open roteiro, other roteiros by name or date, and pages and settings by name.
- One list in one order: what starts with the text first, then the rest, each with its kind.
- ↑/↓ choose. **Enter opens or shows the thing in Patmos and never puts it on air.** Ctrl/Cmd+Enter adds it to the roteiro, when it can be added. Both are written on the row chosen.
- Works while something is live: it covers no part of Programa and stops no key of the output (F2 to F6).
- Ctrl/Cmd+F stays as it is: the library, with its search focused.

## To settle in the draft

- What an empty Ctrl/Cmd+K shows. Recommended: what was opened last.
- Whether commands ("Nova música", "Tela preta") are found too. Recommended: pages and "new" actions yes, anything that changes the output no.

## Notes for the build

- The song index of 18 (`SongIndex`) is the base. Decks, media, announcements and roteiros are few and need only names. No library read on the window thread.
- Ctrl+K must not be taken by a text field: check egui's own editing keys on each system.

## Answers from the owner, 2026-12-27

The recommendations were accepted with the drafts:

- An empty Ctrl/Cmd+K shows what was opened last.
- Pages and "new" actions are found; anything that changes the output is not.

## Done when

- Tests: each kind is found, with and without accents; the tab filter keeps the text; the order; Enter changes nothing on the output; Ctrl/Cmd+Enter adds; locked roteiro; opened over a page, a sheet, a focused field and a dialog (which keeps the keyboard); Esc puts the focus back.
- Measured in release with 5,000 songs and 2,000 files: a key press answers within one frame.
- GLOSSARY.md gets the name of this search.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
