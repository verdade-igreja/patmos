# 73 A section that is in every roteiro

Status: built
Priority: P2
Size: L
Blocked by: 04, 71
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-fixed-*.png`

## Problem

Asked for by the owner, 2026-12-27: "a section on roteiro to be 'global', meaning they are static across any date. They are always there. They are shared across roteiros. When removing them, we should be able to permanently delete, or delete for the current service only."

What a church shows every week (the welcome loop, the offering slides, the Wi-Fi card, the closing) is added again for each service. A run template keeps only the names of the sections, not what is in them (`RunTemplate`), and a copied run order is a copy: a correction in one does not reach the others.

## What

- The menu of a section header gets "Fixar em todos os roteiros". A fixed section has a small pin beside its name, with the tip "Em todos os roteiros".
- **Shared.** There is one section, shown in every roteiro. Its name, its items, their order and its autoplay are the same everywhere: a change made in one roteiro is in all of them. What is live is not shared: only the open roteiro has something on air.
- **Its place** belongs to each roteiro, so the same section can open one service and close another. In a new roteiro it goes where it was in the last one.
- A new roteiro already has the fixed sections, whether it is empty, copied or made from a template or an Emet service.
- **Removing** asks, in the dialog of ticket 71:
  - "Só neste roteiro": it leaves this one, and stays in the others.
  - "De todos os roteiros", red, at the bottom left: it is gone for good, with its items. The songs, slides and media stay in the library.
  - "Cancelar".
- A section taken out of one roteiro can come back from "Adicionar", which lists the fixed sections that are missing.
- "Deixar de fixar" makes it an ordinary section of the open roteiro and takes it out of the others.
- "Desfazer" covers every one of these, in all the roteiros it changed.
- A locked roteiro keeps its fixed sections in place. Editing one from another roteiro does change what the locked one shows, and the notice says so.

## To confirm with the owner, with the draft

1. **Older dates.** Recommended: fixing a section puts it in the roteiros from today on. Past ones stay as they were.
2. **An item removed from inside a fixed section.** Recommended: it leaves every roteiro, since the section is one and the same. "Só neste roteiro" is offered only for the whole section.

## Notes for the build

- Rows of a run order are `items` with an `event_id`. A fixed section needs its own rows that no event owns, and a row per event with its place. Undo (`RunCapture`) and copying a run order must keep both apart.
- `item_id` is what is on air, what has a timing and what the crash recovery stores. A shared item has one id in several roteiros, so each of those must also know the event.
- A migration, tested on a copy of an old library.

## Answers from the owner, 2026-12-27

The recommendations were accepted with the drafts:

- Fixing a section puts it in the roteiros from today on; past ones stay as they were.
- An item removed from inside a fixed section leaves every roteiro.

## Done when

- Tests: an item added in one roteiro shows in another; the place is kept per roteiro; a new, a copied and a template roteiro have it; both ways to remove, each with its undo; taking the pin off; a locked roteiro; an item of a fixed section on air while another roteiro is edited; the crash recovery.
- The migration keeps every run order of an old library as it was.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

Choices made where the ticket and the references said nothing:

- Data: `items.event_id` may be empty. A fixed section's header and items are rows no event owns;
  each run order holds one row of kind `fixed` with its place. The migration only rebuilds the table.
- "From today on" includes today and the free run order (no name). A locked run order is not given a
  newly fixed section. "Deixar de fixar" and "De todos os roteiros" do take it from locked ones, and
  the notice names them.
- Fixing: an ordinary section of the same name in another run order is replaced when all it holds is
  also in the fixed one, so nothing shows twice. Otherwise both stay.
- An item added with no section chosen never falls into a fixed section that closes the run order:
  it goes before them. In a run order with only fixed sections, a new section is made for it. A new
  section also goes before the closing fixed ones.
- Dragging or moving an item into a fixed section puts it in every run order; moving it out takes it
  from all of them. A fixed section moves whole, and only between other sections.
- A run template saved from a run order keeps the names of its fixed sections.
- A slide deck in a fixed section is one item everywhere, so editing it offers no "Só neste roteiro".
- The notice about a locked run order follows changes that are a run-order undo step (add, remove,
  move, rename, pin). Editing the slides of a deck or a section's autoplay does not say it.

Look, against `reference/ux-fixed-*` (`scripts/view-screenshots.sh ux-fixed-built`), differences:

- The header menu is today's: "Autoplay da seção…" first under a line, then "Renomear", the pin
  entry, "Subir", "Descer" and "Tirar" (the draft has "Remover…").
- The dialog's title says "Tirar a seção", as ticket 71's does today.
- The column is today's: "Seções" head with "+ Seção", names in capitals, a "⋯" on every row and an
  "Adicionar" row under each section. The top and bottom bars are today's too ("NO AR", key order).

