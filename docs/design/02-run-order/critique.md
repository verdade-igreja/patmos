# 02 Run order: critique of today's column

Written 2026-12-16, before the design session. It walks today's column against
[principles.md](../principles.md). The screen is `run-order-today`:
`scripts/view-screenshots.sh run-order-today` saves
`target/design/run-order-today/run-order-today-states-<lang>-<1080|680>.png`. Each PNG holds five
columns, each at the run order's shell width (320 at 1080, 252 at 680):

1. A service with three sections, every kind of item, the first song live and an announcement on air.
2. The same service with the live song moved on, a video selected in another section, and the
   Palavra autoplay running.
3. A locked run order with titles longer than the column.
4. The free run order: loose items, no sections.
5. An empty event.

Hover, menus, drag and the open checklist cannot be shown in a still. They come from the code
(`view/run_order.rs`, `view/run_order/checklist.rs`, `app/mod.rs`).

## Findings

Each finding names the principle, the place, and the smallest change that fixes it.

### Asymmetry: a single click on a video row goes on air

- **Place:** `app/mod.rs`, `Action::SelectItem`.
- **Today:** outside preview mode, one click on a video row puts the video on the output. One
  click on a song, deck or image only opens it. In the same list, the same gesture is safe on
  one row and public on the next, and nothing on the row says which.
- **Smallest change:** a click on any row selects and opens it, and never touches the output.
  The video goes on air from the centre, the way a slide does.

### Tally and Dark cockpit: live is red

- **Place:** the live row, which has a `tones.danger` outline and a red "AO VIVO" badge
  (columns 1–3).
- **Today:** red means close or delete. Live is `emphasis` amber, which the top bar and Programa
  already use.
- **Smallest change:** an amber outline and an amber badge. Part 03 makes the same change on
  the slide card.

### Tally: two colours for "on air"

- **Place:** the "No ar" button on an announcement (columns 1–2).
- **Today:** an announcement on air is green, while a song on air is red.
- **Smallest change:** one live colour, amber, for anything on the output. "No ar" keeps the
  button and takes the live colour.

### Dimmed, never gone: the announcement button changes its label

- **Place:** the announcement row's button.
- **Today:** the same button reads "Publicar" and then "No ar", and pressing "No ar" takes the
  announcement off. The label describes the state, not the action, so the operator can't tell
  what a press will do.
- **Smallest change:** "Publicar" and "Parar" as two places, or one fixed action label beside
  a live mark.

### Visible modes: autoplay running shows nothing at rest

- **Place:** the section header (column 2, Palavra).
- **Today:** the gear is drawn only while the header is hovered. A running autoplay changes
  what happens next on the output, but the header looks the same as a stopped one.
- **Smallest change:** when autoplay runs, a mark on the header that is always visible, such as
  the gear lit, or a small "Auto" tag.

### Visible modes: lock has no mark

- **Place:** the column header (column 3).
- **Today:** a locked run order looks the same as an open one, apart from the missing add
  buttons in a free run order. Part 01 left this **open**.
- **Smallest change:** a lock icon next to the event name, drawn only while the run order is
  locked, in a slot that is always reserved.

### Recognition and Five minutes: the editing controls are hover-only

- **Place:** item rows and section headers.
- **Today:** the grip, up, down, remove, the section's "+" and the gear appear only under the
  pointer. Building a run order (task 7) means finding these by sweeping the mouse.
- **Smallest change:** keep them hover-only while the operator is running the event, which is
  what Still and Few choices want. Show them in a visible edit state, or rely on the "⋯" and
  right-click menus, which already hold most of them. **Decide in the session.**

### Few choices and Recognition: two ways to add an item

- **Place:** the free run order and the sections (columns 4 and 1).
- **Today:** the free run order shows a row of three dashed add buttons ("+ ♪ Música",
  "+ Mídia", "+ Slide") under its items. A section adds through a hover-only "+" on its header,
  which opens a menu.
- **Smallest change:** one add pattern: the same add row at the end of each section and of the
  free list, or one "+" in the header.

### Dark cockpit: the type tiles use state colours

- **Place:** the 22-point tile on each row.
- **Today:** a deck is green, which is the colour of "No ar". An image and an announcement are
  amber, the live colour. A song and a video are the same blue, which is also the selection
  colour.
- **Smallest change:** grey tiles. The icon alone says the type.

### Dark cockpit: the checklist bar uses state colours

- **Place:** the footer (columns 1–3).
- **Today:** partly done is amber, which means live. None done is red, which means delete.
- **Smallest change:** a neutral bar for partly done. Green only when all is done, with its
  check mark.

### Glance: the section count has no meaning on its own

- **Place:** the grey "3" at the right of a section header.
- **Today:** the number has no label, and the operator does not need it during the event.
- **Smallest change:** drop it, or move it to the header's tooltip.

### Glance: the live badge shortens the title at 680

- **Place:** the live row, columns 2 and 3 at 252 wide.
- **Today:** "Quão grande é o …". The badge takes about 56 points from the title.
- **Smallest change:** let the outline and the tally carry live, and drop the badge or replace
  it with a dot.

### Standby: nothing says what a click on a row does

- **Place:** the whole list.
- **Today:** a click opens a song in the centre, and puts a video on air (see the first
  finding). A double click on an announcement opens the announcements sheet.
- **Smallest change:** fixing the first finding makes every click mean "open". Then no text is
  needed.

### Tally: can a folded section hide the live row?

- **Place:** a folded section.
- **Today:** a section folds even when the live item is in it. Nothing marks the folded header
  as holding the live item.
- **Smallest change:** a live mark on the folded header.

## What holds

- The column is **still**. Rows are fixed at 32 points. Selecting an item, putting it live, a
  long title or a fold moves no other row. Long titles are ellipsized.
- The selection, a blue outline, and live are told apart, and both show at once (column 2).
- The kinds are told apart by their icons, not only by colour.
- The empty event says what is missing and offers the way to add.

## Questions for the design session

1. Is the run order also where the operator **builds** the service (task 7), or only where they
   **run** it? The answer decides the hover controls and the add pattern.
2. Where do the date and item count go? Part 01 proposed the "⋯" menu's header.
3. Should the announcements stay a section of the run order, or move with the notices?
4. Does the checklist stay a footer of this column? It is used before the service, not during it.
