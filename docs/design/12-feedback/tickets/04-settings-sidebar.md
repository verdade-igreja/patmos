# 04 Settings: a compact Mac sidebar

Status: open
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
