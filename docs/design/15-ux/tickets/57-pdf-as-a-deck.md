# 57 Open a PDF as a deck

Status: open
Priority: P2
Size: M
Blocked by: 50, 53
Design: none needed; words, behaviour or an existing widget

## Problem

Decks accept only png, jpg and webp (`deck.rs`). Pastors send a PowerPoint or a PDF, and the volunteer must export every page as an image by hand.

## What

Decided by the owner, 2026-12-27: PDF only. PowerPoint and Google Slides both export it, so Patmos does not read `.pptx`.

- A PDF chosen in the picker or dropped on the window becomes a deck, one slide per page, in order.
- Pages are drawn sharp enough for the output and fitted without stretching.
- Before building, choose the PDF library: it must work on Linux, Mac and Windows without the volunteer installing anything, and its licence must fit the project. Write the choice here.
- A `.pptx` gets a plain message: "Exporte como PDF no PowerPoint ou no Google Slides e abra o PDF aqui."
- A PDF with a password, or a broken one, gets a plain message too (ticket 26).

Conversion runs off the window thread (docs/speed.md §1 and §6) and shows its progress (ticket 50).

## Done when

- Tests: 4:3 and 16:9 pages, mixed sizes, a password, a broken file, 100 pages.
- The live output does not stutter while a PDF is converted.
- `scripts/check.sh` passes.

## Notes from implementation
