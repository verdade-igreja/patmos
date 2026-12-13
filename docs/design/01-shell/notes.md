# 01 Shell

Approved by the owner on 2026-12-12. The design screen is `shell`:
`cargo run -p patmos --features design -- --design shell`. The draft view is
`crates/patmos/src/app/view/shell_design.rs` and the screen is `crates/patmos/src/app/design/shell.rs`.
Variants A and B were drawn and rejected. They are in commit 18bc317 if they are ever needed.

## Target size

The design target is **1920×1080**. The operator runs the app full screen on a 1080p monitor.
The layout must still work at **1280×680**, the smallest window it supports. Every reference
comes in both sizes. A size between the two grows the columns by the rates below; nothing jumps
except the menu fold.

| Reference | Window |
| --- | --- |
| `reference/shell-live-<lang>-1080.png` | 1920×1080 |
| `reference/shell-live-<lang>-680.png` | 1280×680 |

`<lang>` is `pt-br` or `en`. The PNGs are one pixel per point at scale 1.

## Regions

The numbers are design points at scale 1. Widths that grow use `w` for the window width.

| Region | Size | Holds |
| --- | --- | --- |
| Top bar | full width, 48 tall | brand, menus, on-air status, command keys |
| Run order (left) | `clamp(252 + (w − 1280) / 8, 252, 320)` wide | event header, run order |
| Right column | `clamp(304 + (w − 1280) / 8, 304, 384)` wide | Programa, then Próximo |
| Fundos strip | the centre's width, 176 tall, at the bottom of the centre | the backgrounds |
| Centre | what is left | slide column (30 %) and the preview |

At 1920 that gives 320, 384 and 1216 for the centre. At 1280 it gives 252, 304 and 724.
A 1 px `border.subtle` line separates the right column from the centre.

## Top bar

From left to right:

1. **Brand.** "Patmos", strong body text, in an 88 wide slot.
2. **Menus.** Today's seven root menus as ghost `Button`s, `Size::Sm`, fitted to their text.
   Under a **1600** wide window they fold into one ghost "Menu" button with `Icon::List` that
   opens the same menus.
3. **On-air status**, after an `XXL` gap: an amber pill ("AO VIVO" / "LIVE", strong small text on
   `theme.emphasis`) and the open item with its position ("Grande é o Senhor  2 / 3") in strong
   body text in `theme.emphasis`. Empty when nothing is live. It takes the room left between
   the menus and the keys, and truncates.
4. **Command keys**, right-aligned: seven `shortcut_button`s, 112 wide, `XS` apart, in this
   order: F1 Reiniciar, F2 Esconder texto, F3 Preto, F4 Tirar fundo, F5 Congelar, F6 Tirar
   anúncios, A Auto. Auto is the `strong` one. These are today's shortcuts. The design only
   moves them into one row on the right.

## Event header

The event is collapsed into one row over the run order, in the run order's toolbar rectangle
(`run_order::parts(..).toolbar`): the event name in strong `TextRole::Title`, then a ghost
`IconButton` with `Icon::Dots` at the right. The date and the item count leave the header.
Today's toolbar actions move into the "⋯" menu, with their enable rules unchanged: lock or
unlock, new section, save as template, overwrite template, close the event.
**Open:** where the date and the count show again (the menu's header is the proposal), and
whether lock keeps a visible mark when the run order is locked. Part 02 decides.

## Right column

- **Programa** at the top: today's live monitor slot (`monitors::live_slot_height`) with a 2 px
  `theme.emphasis` outline, since it is what is on the screen.
- **Próximo** directly under it, the same size, with a 1 px `border.control` outline. It is the
  next slide. It is drawn only if it fits entirely in the column.
- **Open:** the space under Próximo. It is empty at 1080 (about 500 points). Candidates: a clock or
  timer, stage notes, the notice queue. Leave it empty until a later part decides.

## Fundos strip

The backgrounds leave the right column and dock under the centre as a strip 176 tall, on
`surface.panel` with a `border.subtle` line on top, `MD` padding:

- **Header row**, `CONTROL` tall: a ghost `IconButton` with `Icon::CaretDown` that folds the
  strip, the label "Fundos" (strong body), the playlist as a `Button` with `Icon::CaretDown`,
  a `segmented` Imagens / Vídeos, and, right-aligned, a `segmented` Preencher / Ajustar /
  Esticar / Original up to 360 wide.
- The header has two sets of widths: label, playlist and kind are 120 / 160 / 200 when the
  strip is at least **1000** wide, and 104 / 96 / 136 below that.
- **Tiles**: one row of 16:9 pictures as tall as the row allows, `SM` apart, each with its
  name under it (`CAPTION_H`, small text, `text.soft`). As many as fit; the rest scroll
  sideways (not drawn in the design). The chosen background has a 2 px `theme.emphasis` outline and its name in
  `theme.emphasis`.
- **Open:** the folded strip's height (the header row alone is the proposal) and whether the
  strip remembers its fold in `ui_*` settings like the other regions.

## Not part of the Shell

The PNGs show today's views where the Shell does not change them. These are known problems,
left to their own parts:

- The run-order row and the slide card show "AO VIVO" in red and in green. Live is amber
  (principles.md). Parts 02 and 03.
- The preview's Anterior / Próximo strip (`ui_strip`) now repeats the Próximo monitor.
  **Open:** drop it, or keep only Anterior. Part 03.
- The centre preview is empty in the design and the monitors paint the slide text themselves,
  because the harness has no output texture. The built view shows the real output.

## Kept as today

The notice bar, the floating panels and the sheet frames are in part 01's scope in plan.md, but
this design keeps them as they are. Only their bounds follow the new centre. Revisit them if
the build shows a clash.

## What it replaces

- `shell::regions`: the fixed 252 panel and the 304 → 480 monitor column (`/ 4`). The new
  rates are above.
- `Regions::backgrounds` under the live monitor and the two-column grid in `backgrounds.rs`.
  They become the fundos strip.
- The top bar's layout (`top_bar::layout_widths`, `status_room`). The menus and shortcuts keep
  their entries and actions.
- The run order's toolbar (`run_order::toolbar`): its heading and five icon buttons become the
  event header and its "⋯" menu.
