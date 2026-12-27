# 91 Ctrl/Cmd+F finds in the lyrics that are open

Status: built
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

- One bar (`view/find_bar.rs`) for both places. Over the slides it stays at the top right; over a text it is at the bottom, with room under the text, so no line can be hidden by it.
- **Searching the slides no longer chooses a slide.** Before, Enter chose the slide found, and with "Publicar com um clique" on that put it on the projection. Now the slide found has the blue focus outline and the words are marked; a click on it does what a click does. The search goes on from the slide clicked last.
- Closing the search does not scroll the slides back.
- In a text, the words found are marked, the current one stronger, and it scrolls into sight. It is marked and not selected, because the keyboard stays in the search. Part of a word is found; case and accents are ignored; nothing is found across two lines (`patmos_library::find_in`).
- Left with the search open, a page opens again without it. While Nova música asks whether to discard, the key does nothing. With a recording running and a song open it does nothing, as Ctrl/Cmd+Shift+F did.
- There is no shortcut list yet; the search button's tooltip says the key.
- Not tried by hand on Windows or a Mac.
