# 91 Ctrl/Cmd+F finds in the lyrics that are open

Status: open
Priority: P1
Size: S
Blocked by: 79
Design: the slide search that exists, no draft

## Problem

Asked for by the owner, 2026-12-27: "when the lyrics are open, let cmd+f to find the text in the current lyrics."

The search inside the open song exists, but behind Ctrl/Cmd+Shift+F, which nobody guesses. Ctrl/Cmd+F, the key every program uses to find in what is open, leaves the song and opens the library.

This changes a line of 79 ("Ctrl/Cmd+F stays as it is"): the search that finds anything is Ctrl/Cmd+K now, so Ctrl/Cmd+F can mean "in here".

## What

- With a song open in the middle, Ctrl/Cmd+F opens the search of its slides, with the field focused. Pressed again, it selects the text typed.
- Enter goes to the next slide found and Shift+Enter to the one before; the words found are marked. Nothing goes on air by searching.
- On the page where a song is written or edited, Ctrl/Cmd+F finds in the text of the lyrics: the match is selected and in sight.
- With the library open, or with nothing that has lyrics open (a video, a picture, an empty middle), Ctrl/Cmd+F opens the library's search, as today.
- Ctrl/Cmd+Shift+F keeps working for those who learned it.
- The tooltips and the shortcut list say the new key.

## Done when

- Tests: a song open; the same key twice; the library open; a video, a deck and nothing open; the song page and Nova música; a dialog keeps the keyboard; with and without accents; Enter, Shift+Enter and Esc; the output never changes.
- `scripts/check.sh` passes.

## Notes from implementation
