# 02 Run order

Approved by the owner on 2026-12-16 (variant A). The design screen is `run-order`:
`cargo run -p patmos --features design -- --design run-order`. The draft view is
`crates/patmos/src/app/view/run_order_design.rs`, the screen `crates/patmos/src/app/design/run_order.rs`.
Today's column was the screen `run-order-today` and the walk against it is [critique.md](critique.md).
Ticket 01 turns that screen into `run-order-built`: the real view drawn with this design's
fixture, the screen every ticket's look check uses.
Variant B (the controls on the hovered row only) was rejected. It is in commit 5cac648.

The guiding rule from the owner: volunteers run this. One way to do each thing, words over
clever icons, and nothing on screen during the service that the service does not need.

## References

Each PNG holds five columns, each at the run order's shell width (320 at 1080, 252 at 680):

| Column | State |
| --- | --- |
| 1 | Montar: a service with three sections, an item selected, everything editable in sight |
| 2 | Rodar: the second song live, the video selected, the Palavra autoplay running |
| 3 | Rodar: Louvor folded over the live song, long titles, an announcement on air |
| 4 | A free run order (no sections), in Montar |
| 5 | An empty event, with the event menu open |

| Reference | Window |
| --- | --- |
| `reference/run-order-states-<lang>-1080.png` | 1920×1080 |
| `reference/run-order-states-<lang>-680.png` | 1280×680 |

`<lang>` is `pt-br` or `en`. The column and the list keep today's numbers: header 46, rows 32,
section headers 28, add rows 26, gap 3, indent 14, grip 14, tile 22, footer 30.

## Two modes: Montar and Rodar

The lock is the mode. The data already has it (`State::locked`); the design makes it visible
and gives each mode its own screen.

- **Montar** (open): the operator builds the service. Every row shows its "⋯", section headers
  too, and the whole row drags to move it (no grip: the owner found the six dots ugly,
  2026-12-18). Each section and the free list end in an "Adicionar" row. The checklist
  is at the foot.
- **Rodar** (locked): the operator runs the service. Rows show only the tile and the title, and
  section headers only the caret, the name and the autoplay gear. No drag, no "⋯", no add rows,
  no checklist; the list takes the footer's room.
- **The switch** is a ghost `IconButton` in the header, left of "⋯": `Icon::LockOpen` with the
  tip "Travar para rodar" in Montar, `Icon::Lock` lit (`.on(true)`) with the tip "Destravar para
  montar" in Rodar. It leaves the "⋯" menu. It keeps its slot in both modes.

Nothing is hover-only any more: today's floating up, down and remove strip and the hover "+"
are gone. Within a mode the column is still; switching modes is the one thing that changes the
rows' insides (the "⋯" slot, the add rows, the footer).

## Rows

- **Item row:** the 22 tile, the title in body text, "⋯" (Montar). Click selects
  and opens, double click as today. Right click opens the same menu as "⋯".
- **The "⋯" menu of an item:** today's right-click entries, then a separator, Subir, Descer and
  Remover (Remover in the danger red, last). In Rodar there is no "⋯"; right click still opens
  today's entries, without Subir, Descer and Remover.
- **Section header:** caret, the name in small semibold capitals `text.step`, the
  folded-live dot, the "AUTO" mark, the gear, "⋯" (Montar). Its "⋯" holds Renomear, Subir,
  Descer, Remover. The item count is gone.
- **The gear** is always drawn on an ordinary section, in both modes, not only on hover. It is
  lit (`.warm(true)`) while autoplay runs, and the word "AUTO" in `emphasis`, small semibold,
  sits left of it in a slot that is always kept. Avisos has no gear.
- **Folded and holding the live item:** a 3-radius `emphasis` dot left of the "AUTO" slot, in a
  slot that is always kept.

## Colour

The theme moved onto the Radix Colors dark scales in the same branch (`theme.rs`, commit
27d1d0f). The run order uses it this way:

- **Live is amber**: a 2 px `emphasis` outline on `surface.card`, and the tile filled `emphasis`
  with a `surface.bg` icon. No "AO VIVO" badge: the title keeps its width.
- **Selected is blue**: a 1 px `accent.base` outline on `surface.card`, as today. Both show at once.
- **Tiles are grey**: `surface.control` with a `text.soft` icon for every kind. The icon says
  the kind.
- An announcement on air is live like any item: amber. No green.

## Adding

One pattern: a dashed "Adicionar" row (`Icon::Plus`, small semibold `text.soft`, a 1 px dashed
`border.control` outline) at the end of each open section and of the free list, in Montar only.
It opens today's add menu: Música, Mídia, Slide. In the Avisos section it opens the
announcements sheet instead, where announcements are made and added. An empty event shows the
hint "Nenhum item ainda. Adicione o primeiro." and one add row under it.

This replaces the hover "+" on a section header and the three dashed buttons of a free run order.

## Announcements

A plain section of the run order, as today. The row has no button: a click selects it and the
centre opens it, where Publicar and Parar already are (`viewer.rs`). While it is on air the row
is live (amber). F6 still takes every announcement off.

## Event header and menu

The header is part 01's (event name, "⋯"), with the lock added left of "⋯". The "⋯" menu opens
with a header of two lines: the date in strong small `text.primary`, the item count in small
`text.muted` (today's `State::meta`). Then Nova seção (Montar only), Salvar como modelo,
Sobrescrever modelo, a separator, and Fechar evento in red. This settles part 01's two open
points: the date and count live in the menu's header, and the lock has a visible mark.

## Checklist

The footer shows in Montar only. The bar is neutral while items are open: `surface.control`
track, `text.soft` fill, `text.muted` count. All done is `status.good` with a check icon. None
done is no longer red, and partly done no longer amber. A run order without a checklist shows
the bar empty, as today. The popup that opens the items is unchanged.

## Open

- **A click on a video row puts it on air in Rápido mode** (critique, first finding). Today the
  same click only opens a song. Left as today; decide with part 03, where slides and the video
  go on air.
- **Does the event switch to Rodar by itself** when the first item goes live? Not now: the
  operator locks it.
- The empty event's hint is covered by the open menu in column 5. Column 5 at rest is column 1
  without rows.

## What it replaces

- `run_order.rs`: `kind_well` (coloured tiles), the "AO VIVO" tag and the red live outline,
  `section_count`, the hover-only floating controls (`RowParts::up/down/remove`) and their
  strip, `section_plus`, `add_buttons` (the free list's three buttons), `publish_button`, and the
  lock entry of `event_entries`.
- `run_order/checklist.rs`: the red, amber and green tones of the bar; the footer in Rodar.
