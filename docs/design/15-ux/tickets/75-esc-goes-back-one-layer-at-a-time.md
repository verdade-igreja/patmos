# 75 Esc goes back, one layer at a time

Status: built
Priority: P1
Size: M
Blocked by: 17
Design: direct

## Problem

Asked for by the owner, 2026-12-27: pressing Esc "should close upper layers of opened stuff until we get back to the initial app page."

Esc already closes dialogs, menus, sheets and pages, but not evenly. `close_page_on_escape` (`app/mod.rs`) does nothing while a text field has the focus: the first press only leaves the field, so it looks as if Esc did not work. Each layer reads the key in its own place (`keys.rs`, `recording.rs`, `view/fundo.rs`, `view/run_order.rs`, `view/backgrounds.rs`, `view/centre/song.rs`), and no test walks from the deepest layer to the start.

## What

- Every press of Esc closes exactly one thing, the one on top, until only the initial screen is left: the run order, the centre and Programa, with nothing open over them.
- From the top: a dialog; a menu or popup; an inline edit, which is cancelled; the search, which is cleared when it has text; a card or view inside a sheet or page (Modelos, a background preview); the sheet; the page; the expanded Fundos strip.
- A text field is not a layer. Esc in a field of a page or sheet closes that page or sheet, as "Voltar" does. What was typed is kept, or asked about, by the same rules as "Voltar".
- On the initial screen Esc does nothing. It never changes the output: what is on air stays on air, and the item open in the centre stays open.
- Recording timings follows ticket 68.
- principles.md, "Recovery", gets this order.

## Done when

- A test for each layer: one press closes it and only it.
- A test that opens the deepest chain of each kind and presses Esc until the initial screen, counting the presses, with the output the same before and after.
- Tests for a focused field on a page and on a sheet, with and without unsaved changes.
- `scripts/check.sh` passes.

## Notes from implementation

`close_on_escape` in `app/mod.rs` holds the whole order, and principles.md repeats it. A field of a page or sheet gets one more frame to hand over what was typed, as with a click on "Voltar"; "Nova música" with a draft asks. The checklist and several chosen rows are layers too.

Found on the way: the test for an open menu always said "no" at the start of a frame, so number keys still acted under an open menu, and also under the run order's questions. Both now block the keys.

Recording timings still cancels on Esc, until ticket 68 is answered.
