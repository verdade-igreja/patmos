# 04 Monitors and the Fundos strip

Approved by the owner on 2026-12-17. The design screen is `monitors`:
`cargo run -p patmos --features design -- --design monitors`. The draft view is
`crates/patmos/src/app/view/monitors_design.rs`, the screen `crates/patmos/src/app/design/monitors.rs`.
Today's column and strip are the screen `monitors-today` and the walk against them is
[critique.md](critique.md); the owner's answers are in [session.md](session.md). Ticket 01 adds the
screen `monitors-built`: the real view drawn with this design's fixture, the screen every ticket's
look check uses.

The guiding rule from the owner: volunteers run this. Amber means "on the output" and nothing else;
a mode the output is in (black, hidden, frozen, the projector closed) says so in words; and a
background goes on air by the same rule as everything in the centre.

## References

Each PNG is the whole window: today's top bar, run order and centre around the new right column and
Fundos strip. Only the column and the strip are binding; the rest is context. `<lang>` is `pt-br` or
`en`, `<h>` is `1080` (1920×1080) or `680` (1280×680). Both frames are binding here: 680 is where the
column is narrow.

| Reference | State |
| --- | --- |
| `reference/monitors-idle-<lang>-<h>.png` | Nothing on air, nothing open |
| `reference/monitors-song-<lang>-<h>.png` | A song on air (slide 2), background "Montanhas" on |
| `reference/monitors-song-end-<lang>-<h>.png` | The same on the last slide: Próximo "Fim de Manhã no monte" |
| `reference/monitors-black-<lang>-<h>.png` | The same, blacked out (F3) |
| `reference/monitors-frozen-<lang>-<h>.png` | The same, frozen (F5) |
| `reference/monitors-no-projection-<lang>-<h>.png` | The same, the projector window closed (F7) |
| `reference/monitors-auto-<lang>-<h>.png` | A deck on air, Auto running, 40 % of its time left |
| `reference/monitors-auto-waiting-<lang>-<h>.png` | The same, Auto waiting for the operator |
| `reference/monitors-video-<lang>-<h>.png` | A video on air; the strip on Vídeos; Próximo "Nada depois" |
| `reference/monitors-tile-selected-<lang>-<h>.png` | Switch off: tile 4 selected (blue), tile 2 on air |
| `reference/monitors-tile-menu-<lang>-<h>.png` | The right-click menu of the tile on air |

The tile pictures are grey stand-ins and the monitor pictures are the standard look painted by the
screen; the app paints the real output there.

## Numbers

All at scale 1, named at the top of `monitors_design.rs`; they move with the view.

| Const | Value | What |
| --- | --- | --- |
| `HEADING_H` | 22 | The heading row over each picture ("Programa", "Próximo") |
| `INFO_H` | 22 | The row under Programa |
| `AUTO_BAR_H` | 3 | Auto's time bar, at the top of the info row |
| `NEXT_RATIO` | 2/3 | Próximo's width against Programa's |
| `LIVE_STROKE` | 2 | The live outline, on Programa and on the tile on air |
| `PILL_H` | 18 | The cleared badge; also the video mark's height (its width is 1.2×) |

Gaps: `space::MD` around the column and the strip; `space::SM` between a heading and its picture,
the picture and the info row, and between tiles; `space::LG` between the info row and Próximo's
heading. The strip header is `size::CONTROL` high; a tile's name row is `size::CAPTION_H`.

## Programa

From the top: the heading row, the picture, the info row. All three are always laid out, so nothing
moves when a state changes (the Still rule).

- **Heading:** "Programa" in strong body text, `text.primary`. At its right, while something is
  cleared, the **cleared badge**: today's `clear_badge` text ("Preto", "Sem texto", "Sem fundo",
  joined as today) in strong small text, `black_text` on `warm_fill`, `radius::SM`, `PILL_H` high,
  `space::SM` side padding.
- **Picture:** 16:9, the column's width inside the padding. **No "AO VIVO" pill and no background
  name** on it (`monitors::overlay` goes).
- **Outline:** `LIVE_STROKE` `emphasis`, outside, while something is on the output *and* the
  projector is open. Otherwise 1 px `border.control`.
- **Caption in the picture** (today's centred caption on the scrim), one at a time, first match:
  1. the projector is closed: "Projeção desligada · F7" / "Projector off · F7", and the picture is
     dimmed under it (`surface.bg` at 90 %);
  2. nothing on air: "Nada no ar" (today's `nothing-live`);
  3. black: "Preto" (`badge-black`).
  "Sem texto" and "Sem fundo" have no caption: the picture shows it, and the badge names it.
- **Info row**, `INFO_H`, always reserved:
  - left: "Fundo: <name>" / "Background: <name>" in small `text.soft`, ellipsized, while a
    background is chosen; empty otherwise;
  - right: Auto's state. Running: "Auto · 6 s" in small `text.soft`, and a bar `AUTO_BAR_H` high
    across the top of the row, `surface.control` track, `accent.base` fill for the time left.
    Waiting: "Auto aguardando · aperte →" / "Auto waiting · press →" in strong small
    `text.primary`, no bar. Off: nothing.
  - **Frozen** takes the whole row: "Congelado · F5" / "Frozen · F5", strong small `black_text` on
    `warm_fill`, `radius::SM`. The notice no longer names "Descongelar".

## Próximo

Its heading "Próximo" in strong body `text.soft`, then the picture: `NEXT_RATIO` of Programa's
width, 16:9, left-aligned, 1 px `border.subtle` outline. No info row. When it shows nothing it says
why, as a caption in the picture:

| When | Caption |
| --- | --- |
| Nothing on air and nothing chosen | "Nada no ar" |
| The live item has nothing after it (video, image, announcement) | "Nada depois" / "Nothing after" |
| The last slide of a song is live | "Fim de <título>" / "End of <title>" |

The column below Próximo is left empty (the strip stays under the centre, session question 1).

## The Fundos strip

It stays under the centre, full width, `STRIP_H` as today, foldable as today.

- **Header:** the fold (ghost `IconButton`, `Icon::CaretDown`), "Fundos" in strong body, the
  playlist `Button` with its caret, the Imagens / Vídeos `Segmented`. Today's widths
  (`header_widths`). **The four encaixe buttons go.**
- **Tiles:** one row, 16:9, scrolling sideways as today. The name under the picture in small text.
  Outline (`radius::SM`, inside):

  | Tile | Outline | Name |
  | --- | --- | --- |
  | Its background is on the output and seen | `LIVE_STROKE` `emphasis` | `emphasis` |
  | Selected (switch off) | 1 px `accent.base` | `text.soft` |
  | Chosen, but the output is black or the background hidden (F3, F4) | 1 px `border.control` | `text.soft`, "<name> · escondido" / "<name> · hidden" |
  | Any other | 1 px `border.subtle` | `text.soft` |

- **A video tile** shows its picture with a small "▶" mark at the top left, `space::XS` in:
  `surface.scrim` chip, `PILL_H` high, 1.2× `PILL_H` wide, small `text.primary`. The large play
  glyph goes. The picture is today's (no poster frame; see Open).
- **The hover "Visualizar" button goes**; it is in the menu.

### Going on air

The tiles follow the centre's switch "Publicar com um clique", through `view::on_air`, as every
card does: switch off, a click selects (blue) and a double click puts it on air; switch on, a click
puts it on air. A double click on the tile already on air does nothing. Ctrl/Cmd-click and
Shift-click still add to the selection (for the encaixe of several files). The tiles take no Enter.
While a recording is open, a gesture that would go on air changes nothing
(`recording::pointer_allowed`), as in the centre.

### The tile's menu

Right-click, the kit `Menu` with values and submenus (part 03):

1. "Usar como fundo" / "Use as background" (today's Publish)
2. "Tirar fundo" / "Remove background", value "F4" (today's Unpublish)
3. separator
4. "Encaixe do arquivo ›" / "File's fit ›", value: the selection's encaixe ("Preencher" …, empty
   when they differ). The submenu: Preencher, Ajustar, Esticar, Original, the current one ticked.
   It applies to the selection, as today's header did.
5. "Visualizar" / "Preview" (today's hover button, `Intent::Preview`)

## Open

- **Video poster frames** (session): a decoded first frame per video is not in this part. Video
  tiles keep today's picture with the new mark. A later ticket may add posters.
- **The shortcut strip's label swaps** ("Mostrar tudo", "Descongelar") are part 01's.

## What it replaces

- `monitors.rs`: `overlay` (the red "AO VIVO" pill and the background name pill), the caption's
  badge layout, `paint_frozen_notice` ("Congelado" + the Descongelar hint), `paint_auto_strip`
  ("aguardando você" in muted text), `next_state`, and Próximo at Programa's size.
- `shell.rs`: the always-on amber stroke around the live picture; `monitor_overlay`.
- `right_column.rs`: the clear flags as a caption in the picture (`live_monitor_caption` keeps
  "Nada no ar" and "Preto" only).
- `backgrounds.rs`: the header's encaixe `Segmented` (`Intent::SetEncaixe` from the header,
  `Control::Mode`), the hover preview button, `Intent::Publish` on a double click outside the
  on-air rule, the large play glyph, the amber on a chosen tile that is not seen.
