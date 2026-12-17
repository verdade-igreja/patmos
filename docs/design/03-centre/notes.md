# 03 Centre

Approved by the owner on 2026-12-16. The design screen is `centre`:
`cargo run -p patmos --features design -- --design centre`. The draft view is
`crates/patmos/src/app/view/centre_design.rs`, the screen `crates/patmos/src/app/design/centre.rs`.
Today's centre is the screen `centre-today` and the walk against it is [critique.md](critique.md);
the owner's answers are in [session.md](session.md). Ticket 01 adds the screen `centre-built`:
the real view drawn with this design's fixture, the screen every ticket's look check uses.
Variants A and B (a "Publicar" button in the header, or on the selected card) and a button-shaped
toggle were drawn and dropped; see session.md.

The guiding rule from the owner: volunteers run this. One way to put anything on air, a slide
is the target (not a button next to it), and settings live in the item's menu, not on the surface.

## References

Each PNG is the whole 1920×1080 window: today's top bar, the part 02 run order, the right
column and the Fundos strip around the new centre. Only the centre is binding; the rest is
context (the Fundos strip is part 04). `<lang>` is `pt-br` or `en`.

| Reference | State |
| --- | --- |
| `reference/centre-nothing-<lang>-1080.png` | Nothing open |
| `reference/centre-song-<lang>-1080.png` | A song, switch off: Verso 1 (2nd card) live, Verso 2 (4th) selected |
| `reference/centre-song-single-<lang>-1080.png` | Switch on: the selection is the live slide |
| `reference/centre-song-hint-<lang>-1080.png` | Switch off, the hint bubble open |
| `reference/centre-song-single-hint-<lang>-1080.png` | Switch on, the hint bubble open |
| `reference/centre-deck-<lang>-1080.png` | A deck of nine images, image 3 live |
| `reference/centre-deck-menu-<lang>-1080.png` | The same, with the item menu open |
| `reference/centre-video-<lang>-1080.png` | A video live, playing at 1:23 of 4:10 |
| `reference/centre-image-<lang>-1080.png` | An image open and selected, not live |
| `reference/centre-announcement-<lang>-1080.png` | An announcement open and selected, not live |

Only the 1080 frame is drawn for now (the owner's call). The fit tests still run at 1280×680
and 960×510.

## Numbers

All at scale 1, named at the top of `centre_design.rs`; they move with the view.

| Const | Value | What |
| --- | --- | --- |
| `HEADER_H` | 46 | The header row, as the run order's |
| `TILE` | 22 | The kind tile |
| `CLICK_W` | 180 | The switch with its label, either language |
| `HINT_W` | 300 | Wrap width of the hint bubble's text |
| `SLIDE_MIN_W` | 280 | The narrowest slide card; the grid takes as many columns as fit |
| `SLIDE_LINES`, `LINE_H`, `HEADING_H` | 4, 19, 18 | A slide card: heading, then up to four lines |
| `DECK_MIN_W` | 200 | The deck card at the default zoom |
| `BADGE_H` | 18 | The "AO VIVO" badge |
| `LIVE_STROKE` | 2 | The live outline |
| `VIDEO_THUMB_W` | 320 | The video picture (at most 45 % of the card) |
| `IMAGE_H` | 360 | The image picture's height |
| `NOTICE_MAX_W` | 720 | The announcement card's widest |
| `MENU_W`, `MENU_ITEM_H` | 264, 28 | The item menu |

Gaps are `space::MD` between cards, `space::LG` around the body and as the header's side padding.

## The header

One row for every kind, `HEADER_H` high, a 1 px `border.subtle` line under it. From the left:
the kind tile (`surface.control`, `text.soft` icon, as the run order's), the title in strong
`TextRole::Title`. From the right, `space::LG` in: "⋯", `space::SM`, the hint icon, `space::XS`,
the switch. The title ellipsizes before the switch. Nothing open: an empty tile outline and
"Nada aberto" in `text.muted`; "⋯" dimmed; the switch and the hint stay.

- **"⋯"** (ghost `IconButton`, `Icon::Dots`, lit while its menu is open) opens the item menu: the
  same menu as the run order row's "⋯", same code (`run_order::entries`).
- **The switch** is the kit's `Switch`, label "Publicar com um clique" / "Publish on one click",
  `CLICK_W` wide. Off (the default): neutral. On: lit blue. Its label never changes. It is
  today's `preview_mode` turned round (on = `preview_mode == false`), stored as today.
- **The hint icon** (ghost `IconButton`, `Icon::Info`, lit while open) opens a bubble under it,
  right-aligned: `surface.card`, 1 px `border.control`, `radius::MD`, body text wrapped at
  `HINT_W`, `space::MD` padding. Off: "Dois cliques põem no ar. Com o teclado: o primeiro Enter
  seleciona, o segundo põe no ar." On: "Um clique ou Enter põe no ar." A click anywhere else
  closes it.

## Going on air

One rule for every kind: the card is the target.

- **Switch off:** a click selects (blue), a double click puts it on air. Enter on a selected card
  that is not on air puts it on air; Enter with nothing selected selects the first (or the one
  after the live one).
- **Switch on:** a click puts it on air (and selects it). Enter puts the selected card on air.
- **Taking off air** is the top bar's job, as for a song: F3 Esconder tudo, F6 Tirar anúncios,
  or putting something else on air. "Despublicar" and "Parar" leave the centre.
- Space, arrows, PageUp/PageDown and 1–9 keep today's meaning (next, previous, sections).

## Colour

- **Live is amber:** a `LIVE_STROKE` `emphasis` outline on `surface.card`, and the "AO VIVO"
  badge (`emphasis` fill, `surface.bg` caption, strong) in the card's top-right corner. The same
  amber as the top bar and Programa. No green.
- **Selected is blue:** a 1 px `accent.base` outline. At rest: 1 px `border.subtle`. Live wins.

## Each kind

- **Song:** the slides fill the centre in a grid, `SLIDE_MIN_W` wide at least, as many columns as
  fit, scrolling down. A card: the heading (`TextRole::Caption`, strong, `text.step`), then the
  lines in body text. No preview, no "Anterior"/"Próximo", no graph (hidden; its Ver toggle stays).
- **Deck:** the images in a grid from the top, 16:9, numbered top-left on a `surface.scrim` chip.
  The last tile is a dashed "Adicionar imagens" (opens the file dialog; files can also be dropped,
  as today). Images are reordered by drag here, in Montar and Rodar. No "×" on the cards: a card's
  right-click menu has "Remover imagem".
  Previous and next are the keys; Auto is the top bar's.
- **Video:** one card: the picture left (the playing frame when live), the transport right: Tocar
  and Pausar as two buttons (the one that does nothing now dimmed), restart, the clock; the seek
  track (amber when live); Volume; the end action as a read-only caption "Ao terminar: …". The
  transport works on the live video and is dimmed while this video is not on air.
- **Image:** the picture at its own aspect, `IMAGE_H` high, in a card.
- **Announcement:** a card at most `NOTICE_MAX_W` wide, the text in `TextRole::Title`, wrapped;
  a badge slot always kept above the text.
- **Nothing:** "Clique em um item do roteiro para abri-lo aqui." centred, `text.muted`.

## The item menu

The run order row's menu (part 02) gains the settings that leave the centre, each with its
current value muted on the right and "›" for a submenu. The centre's "⋯" opens the same menu.

| Kind | Entries added |
| --- | --- |
| Song | Modelo de letra › (today's list moves into the submenu), Gravar tempos, Editar arranjo |
| Deck | Encaixe do arquivo ›, Tempo por imagem › (5 s / 10 s / Outro…), ✓ Repetir no fim, Renomear… |
| Video | Ao terminar › (Voltar ao fundo / Repetir / Manter último quadro), Encaixe do arquivo › |
| Image | Encaixe do arquivo › |

Encaixe is stored on the file, so its submenu says so: "Encaixe do arquivo". On a deck with
several images selected it applies to the selection, as today's row did. The run order's
Subir, Descer and Remover stay at the end in Montar (part 02). The deck-menu reference shows
the order.

## Open

- **Slide edit, search and deck zoom** are not drawn. Decided by the owner (the four defaults):
  - edit: the card's right-click menu "Editar texto" opens today's edit box in place (today's
    pencil shows on hover only, which the doctrine forbids);
  - search: today's field stays at the foot of the slide grid, in a fixed slot;
  - zoom: Ctrl/Cmd + wheel over the deck grid; the "−  100 %  +" leaves the header.
  - video: it goes on air by its card; its transport is dimmed until it is on air.
- **Encaixe of the Fundos strip** moves to the tile's context menu (session.md). That strip is
  part 04; it is not built here.
- **Volunteers and "⋯":** try the item menu with two volunteers after the build (session.md).
- **"⋯" acts on the run order's row, not the open item** (ticket 02): with a library song open
  while another run-order song is selected, "⋯" is enabled and acts on the selected row.
  `OpenItem` carries no id; the menu should follow the open item, or be disabled when they differ.

## What it replaces

- `centre/mod.rs`: the split's hint band and `paint_click_mode` (the "Clique: …" sentence); the
  placeholder bands with nothing open.
- `centre/song.rs`: the Normal / Rápido bar and the green "Ao vivo" (`Intent::Quick`,
  `Intent::GoLive`), the preview band with "Anterior" and "Próximo" (`show_preview`), the text
  model picker (to the item menu), the green "AO VIVO" tag and the blue fill of a live slide.
- `viewer.rs`: the control bar's encaixe row, Publicar / Despublicar (`Intent::Publish`,
  `ClearLive`), the announcement's Publicar / Parar (the card gesture publishes; F6 stops),
  the end-action buttons, the deck's interval and loop controls and rename button (to the menu),
  the remove "×" on deck cards, the vertical centring of the deck grid, and the blue live card.
- `top_bar.rs`: `click_mode_text`.
