# 02 The row under Programa: background, Auto, frozen

Status: open
Blocked by: 01
Design: ../reference/monitors-song-pt-br-1080.png, ../reference/monitors-frozen-pt-br-1080.png, ../reference/monitors-auto-pt-br-1080.png, ../reference/monitors-auto-waiting-pt-br-1080.png, the same at 680, ../notes.md#programa

## What

The row under Programa's picture, `INFO_H` = 22, after `space::SM`, always reserved. Draft:
`info_row` in `view/monitors_design.rs`. Real view: `view/monitors.rs`.

- **Left:** "Fundo: <name>" / "Background: <name>" (new i18n key with the name as an argument),
  small `text.soft`, ellipsized to the room Auto leaves, while a background is chosen. The name
  comes from what fed today's overlay's `background` (`live_background` in `app/mod.rs`).
- **Right, Auto:**
  - running: "Auto · <n> s" in small `text.soft`, and a bar `AUTO_BAR_H` = 3 across the top of the
    row: `surface.control` track, `accent.base` fill for the part of the time left;
  - waiting: "Auto aguardando · aperte →" / "Auto waiting · press →", strong small `text.primary`,
    no bar (replaces "aguardando você" in muted text);
  - off: nothing.
- **Frozen** takes the whole row: "Congelado · F5" / "Frozen · F5", strong small `black_text` on
  `warm_fill`, `radius::SM`. Replace `FrozenNotice`'s title and hint (the hint named
  "Descongelar"); drop i18n keys left unused.
- Remove `paint_auto_strip` and `paint_frozen_notice` as they are today.

## Done when

- Behaviour: tests that frozen wins over Auto and the background; that Auto's label and bar follow
  `AutoMark`; that the row's height is the same in every state.
- Fit: 1280×680 and 960×510, both languages: a long background name ellipsizes before Auto's label,
  and "Auto aguardando · aperte →" fits beside "Fundo: Montanhas" at 680 (if not, the name gives way).
- Look: `scripts/view-screenshots.sh monitors-built`; the info row in the four references above,
  1080 and 680, both languages. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

