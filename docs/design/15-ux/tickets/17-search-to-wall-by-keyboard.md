# 17 From Ctrl+F to the song without the mouse

Status: open
Priority: P1
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

Ctrl/Cmd+F focuses the search, but the list has no arrow keys (no arrow handling in `view/library.rs`) and nothing is chosen while typing, so Enter does nothing until a click. For a surprise song that is type, reach for the mouse, find, click, click. Ctrl+F also does nothing while a sheet is open, without a word.

Esc also differs from principles.md: with the search focused it takes one press to leave the field and another to leave the page (`close_page_on_escape`, `app/mod.rs:2240`), while the document puts the page first.

## What

- Typing chooses the first result and shows its slides. ↑/↓ change the choice while the field keeps the focus, and the list scrolls to it.
- Enter adds it. Ctrl/Cmd+Enter is "Mostrar agora". Both keys are shown on their buttons.
- After adding, the text is selected, ready for the next search. The added row flashes no colour but scrolls into view in the run order.
- The same in Slides, Mídia and Anúncios.
- With a sheet open, Ctrl+F says on the notice bar why it did not open.
- Esc in the search clears the text first, then leaves the page. Update the Esc order in principles.md to say so.

## Done when

- A test types a query, moves twice and adds, without a pointer event.
- "Mostrar agora" keeps its rule: it opens the song and puts nothing on air.
- Tests for Esc: with text, without text, and with an inline editor open (it cancels the edit only).
- `scripts/check.sh` passes.

## Notes from implementation
