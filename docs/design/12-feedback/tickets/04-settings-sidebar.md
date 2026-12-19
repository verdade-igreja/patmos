# 04 Settings: a compact Mac sidebar

Status: done
Design: owner, 2026-12-18: "the configuration page is too crowded; shrink the left menu items
(Telas e som …). The split between the menu and the content page does not split well: a single
colour, things floating around. Take inspiration from how the Mac splits those sections."
Today: ../reference/today-settings-pt-br.png.

## What

`app/view/settings.rs` (and its design twin in `view/settings_design.rs` if the screenshots use
it). Like macOS System Settings:

- **Sidebar**: width `SIDEBAR_W` 220 (was ~420), its own surface `theme.surface.panel` (one step
  from the content's `surface.bg`), full height of the page, with a 1 px `border.subtle` hairline
  on its right edge. Content gets the rest.
- **Rows**: height `size::CONTROL` (28), `space::SM` side padding, Body text, `radius::SM`
  selected fill `accent.base` with white text (Mac's sidebar selection), hover `surface.hover`.
  The status word goes; keep only the small status dot (6) at the row's right end, its colour as
  today. Group headers: Small, `text.muted`, not upper case, `space::MD` above each group.
- **Content**: a page title (the row's name, Title role) at the top, then the content in grouped
  "cards": each group on `surface.card`, `radius::MD`, 1 px `border.subtle`, rows inside separated
  by hairlines (Mac grouped form). Max content width 720, left aligned.
- The "Voltar / Configurações" header stays.
- Still rule holds: the selection only changes colours.

## Done when

- Tests: the existing settings fit tests at 1280×680 and 960×510 in both languages, updated to
  the new widths; a row's rect does not depend on selection or status.
- Look: `today-panels` settings states (output, phone, obs, updates, plugins…), both languages;
  compare with today's PNG and write the differences under Notes.
- `scripts/check.sh` passes.

## Notes from implementation

- Sidebar is `SIDEBAR_W` 220, `surface.panel`, full height of the page body under the
  existing "Voltar / Configurações" header, with a 1 px `border.subtle` hairline on the
  right. The shell passes the unpadded page body so the sidebar meets the header line.
- Rows are `size::CONTROL` (32 in the current scale; the ticket's "(28)" is the old step).
  Side padding is `space::SM`. Selection is a solid `accent.base` fill with
  `tones.accent.text` (white). `accent.on` is dark, so it is not the ink. Hover is
  `surface.hover`. The status word is no longer painted; the 6 px dot stays, and the
  word is still in the accessibility label. Group headers are Small, `text.muted`,
  sentence case, with `space::MD` above each group.
- Content: the open row's name as a Title, then grouped cards (`surface.card`,
  `radius::MD`, hairline) with hairlines between rows. The column is left aligned and
  capped at 720. Fundo animado keeps the full remaining width: a 720 cap would fold its
  grid. Emet already caps itself at 720. Both get the page title above their own layout.
- Row rectangles are the full sidebar width and `size::CONTROL` tall. The still-rule
  test checks they do not move with the chosen row or the status word. Fit tests at
  1280×680 and 960×510, both languages, use the new full-height body.
- Screenshots (`scripts/view-screenshots.sh today-panels`), both languages, against
  `today-settings-pt-br.png`: the old list was one colour with the body, status words
  beside each row, uppercase group captions, and a soft selected fill with an outline.
  The new pages split the sidebar from the content, drop the words, and put Telas, Som,
  Celular, OBS, Atualizações and Diagnóstico in cards. English shows the same split
  ("Screens", "Animated background" fits). Fundo animado still stacks its filters and
  quick panel in the centre column; the title sits above that grid. The right column
  still shows Próximo (ticket 01). Diagnóstico is still a row (ticket 05).
- Church-screen faces, necks and stands use `surface.control` with a `border.subtle`
  hairline, so they stay visible on the card. Card widget ids are salted by card
  order, not by the card's origin. Each group caption has one `space::MD` above it.
  The content starts at the sidebar's right edge, against the hairline.

