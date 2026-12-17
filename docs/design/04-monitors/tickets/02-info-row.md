# 02 The row under Programa: background, Auto, frozen

Status: done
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

- The info row matches the four references (song, frozen, auto, auto-waiting) at 1080 and 680, in pt-BR and en. Compared `target/design/monitors-built/` with `docs/design/04-monitors/reference/`; that rectangle is the same pixels. Frozen fills the row, Auto's label and the 3 px bar sit on the running state, and the waiting line has no bar.
- Próximo is still today's: the picture is the full column width, the outline is 1 px `border.control`, and idle does not say "Nada no ar" / "Off air" inside it. The reference is `NEXT_RATIO` wide with a `border.subtle` outline and that caption. A later ticket.
- The Fundos strip is still today's: the four encaixe buttons stay, and a chosen tile keeps today's outline. A later ticket.
- The 1 px rule on the column's left edge is gone. The approved column is flat `surface.bg`; the draft fills over that line, and the references have no separator there.
- Review: the operator window only repainted when Auto's slide was due, so "Auto · n s" and the bar stood still. It now repaints at the countdown's next whole second, or every 250 ms for the bar, whichever is first; the label rounds up to whole seconds (6, 5, …, 1) instead of showing decimals.
