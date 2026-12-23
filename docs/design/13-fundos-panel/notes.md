# 13 Fundos panel

**Nothing in this part starts until Gustavo says so.** He approved the plan on 2026-12-22 as
"approve, build later". The tickets are written; no design screen and no code exists yet.

What he asked for: the panel reaches the right edge of the app and the right column gets shorter;
a choice of how many rows are shown (default 1); search by name and by colour; the Imagens / Vídeos /
Animados menu on the left, right at every window size; a horizontal slider; up and down arrows on the
right to move one row; an expand button that fills the centre; "Novo fundo" as a button in the header.

## Decisions (approved 2026-12-22)

1. **Horizontal slider:** a position bar under the tiles; dragging it runs through all the fundos.
2. **Arrows and mouse wheel** move exactly one row. Bar, arrows and wheel share one position.
3. **Rows:** a header button, "1 linha ▾", with a menu of 1 to 4. The choice is saved. A choice that
   does not fit the window is greyed out (a 1280×680 window is expected to fit 2).
4. **Colour search:** typing "azul" finds names with "azul" and pictures that are mostly blue. A
   button offers about 8 colours.
5. **A video's colour** comes from its thumbnail (its first frame).
6. **Search covers** the open tab and the open playlist. It clears on restart.
7. **Expanded** covers the centre and the docked panel's place. The roteiro, Programa, the live text
   list and the F-keys stay visible.
8. **Leaving expanded:** the same button, Esc, or opening a roteiro item or a page. The app never
   starts expanded.
9. **"Novo fundo"** shows on all three tabs and always opens the animated editor.

Header order: fold, "Fundos", Imagens / Vídeos / Animados, playlist, search, colour, rows, Novo fundo,
expand.

## Tickets

| # | Ticket | Blocked by | Suggested model |
| --- | --- | --- | --- |
| [01](tickets/01-design-screen.md) | Design screen and frozen references | Gustavo's go | Opus, with Gustavo |
| [02](tickets/02-full-width.md) | The panel reaches the right edge | 01 | Sonnet |
| [03](tickets/03-header-and-novo-fundo.md) | Header order and the Novo fundo button | 02 | Sonnet |
| [04](tickets/04-kit-position-bar.md) | Kit: position bar and two icons | 01 | Sonnet |
| [05](tickets/05-grid-and-rows.md) | Grid, rows, arrows, position bar | 03, 04 | Opus |
| [06](tickets/06-search-by-name.md) | Search by name | 05 | Sonnet |
| [07](tickets/07-expanded-view.md) | Expanded view | 05, 06 | Opus |
| [08](tickets/08-search-by-colour.md) | Search by colour | 06 | Opus, Sonnet for the button |

02 → 03 and 04 can run side by side.

## Shared with part 14 (the fundo animado editor)

- **"Novo fundo":** 13/03 owns the header button. Part 14 owns the editor it opens
  (`Sheet::Fundo`). The way in, `Intent::NewLook` → `open_fundo_sheet`, does not change.
- **Search:** one matcher serves this panel and "Modelos…" (14/09). It lives in
  `crates/patmos/src/app/fundo_search.rs`. The first of 13/06 and 14/09 to be built creates it;
  the other uses it. The colour classifier follows the same rule between 13/08 and 14/09.

## Not verified

The plan came from reading code; nothing was run. The tile counts, row heights and header widths in the
tickets are arithmetic. Ticket 01 settles them.
