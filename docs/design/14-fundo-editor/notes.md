# 14 Fundo animado editor

**Nothing in this part starts until Gustavo says so.** He approved the plan on 2026-12-22 as
"approve, build later". On 2026-12-24 he said to build all tickets. Ticket 04 drew the design
screen; Gustavo has not approved the PNGs yet.

What he asked for: a better editor, with all the relevant controls of the church-backdrop project
(`/home/valiati/repos/verdade/church-backdrop`, read at c9baf2c). The engine is not behind: all 82
movements are in Patmos, and it saves and draws almost every setting. The editor does not show them.
Both repos are GPL-3.0-or-later, so code can be ported.

## Novo fundo, redrawn (owner, 2026-12-31)

Replaces the tabbed editor below. The preview takes half the width on every screen.

- **First screen:** six movements as styles (names on the pictures, 1 px apart), one bar with the
  four colours, Brilho and Velocidade, "Mais ajustes…".
- **Ver os 136:** every ready look, three columns, search, "Manter minhas cores", Desfazer.
- **Mais ajustes:** Ajustes (vignette, smoothing, BPM), Cores (16 palettes, four colours through the
  picker), Camadas. Exportar vídeo… is in the footer. The name has a pencil in the head.
- **Gone:** Sortear and its three locks.

The design screen `fundo-editor` and its PNGs below still draw the earlier editor.

## Decisions (approved 2026-12-22)

1. **"Usar agora" stays**, made smooth. Dragging a control never changes the projector.
2. **At most 3 movements** (`MAX_MOVEMENTS`). church-backdrop allows 8; each one is a full drawing of the
   screen.
3. **The 136 looks live in "Modelos…"**, not in the Fundos strip. Only the ones used or saved enter it.
4. **Microphone beat following: later** (ticket 14, deferred). Typed BPM first.
5. **Export: H.264 and ProRes.** No HAP.

Layout: a large preview on the left; tabs **Básico**, **Cores**, **Camadas** on the right; "Modelos…" and
"Sortear". The quick path (click, colour, "Usar agora") stays as it is.

Left out: play / pause and scrub, church-backdrop's R, Space and arrow keys (they are the operator's
slide keys), autosave of the draft, command-line export, HAP, a free export size.

## Design screen (ticket 04, drawn 2026-12-24)

Screen `fundo-editor`. Draft view `crates/patmos/src/app/view/fundo_editor_design.rs`, fixture
`crates/patmos/src/app/design/fundo_editor.rs`. Critique of today's editor: [critique.md](critique.md).

PNGs in [reference/](reference/), named `fundo-editor-<state>-<lang>-<tag>.png`. States: `basico`,
`cores`, `camadas-1`, `camadas-3`, `modelos`, `picker`, `export`. Frames `1080` and `680`, pt-BR and
en. **Waiting for Gustavo's approval.** Do not treat these PNGs as frozen.

The sheet is Big. The quick panel does not change. Nothing scrolls except the Modelos grid.

- Left: preview fitted in a reserved 16:9 area, switch for sample lyrics, caption that the projector
  keeps the earlier look until "Usar agora".
- Right, `COL_W`: tabs Básico / Cores / Camadas; Modelos…, Sortear, three lock icons.
- **Básico:** movement with previous / next, brightness, speed in seconds, BPM, beats, "Tap = 1",
  dark edges, band smoothing, name.
- **Cores:** 16 schemes in two columns of eight, then field colour and three lights. "Outra…" opens
  the picker card over the preview, so the scheme names stay readable.
- **Camadas:** one to three movements; unused slots stay reserved. Pick one, then strength, zoom,
  variation, hue, saturation, speed ×. On the base, strength and speed × are dimmed in place.
- **Modelos…** replaces the body: search, "Manter minhas cores", a grid of pictures. At 1280×680 the
  tiles are four columns so the pt-BR names fit.
- **Export** opens a card: size, frames per second, format.
- Bottom row as today: Exportar vídeo…, Salvar como novo, Salvar, Usar agora.

The slider rows and the colour picker on this screen are stand-ins. Ticket 05 adds the kit widgets.

### Consts (`fundo_editor_design.rs`)

| Const | Value |
| --- | --- |
| `COL_W` | 420 |
| `LABEL_W` | 96 |
| `VALUE_W` | 52 |
| `ARROW` | `size::CONTROL` (32) |
| `SCHEME_H` | `size::CONTROL_SM` (24) |
| `CHIP` | 12 |
| `SEARCH_W` | 280 |
| `TILE_NAME_H` | 28 |
| `TILE_MIN_W` | 240 |
| `PICKER_W` | 248 |
| `PICKER_H` | 292 |
| `HUE_H` | 16 |
| `SHADE` | 160 |
| `EXPORT_CARD_W` | 400 |
| `EXPORT_CARD_H` | 268 |
| `BPM_W` | 64 |
| `BEATS_W` | 56 |
| `TAP_W` | 96 |
| `MODELOS_W` | 128 |
| `SORTEAR_W` | 112 |
| `LYRICS_W` | 220 |
| `EXPORT_W` | 180 |
| `AS_NEW_W` | 168 |
| `KEEP_W` | 120 |
| `USE_W` | 160 |
| `CAPTION_H` | 22 |
| `LIVE_STROKE` | 2 |
| `MARK_R` | 5 |

### Proposed answers (not Gustavo's)

Ticket 04 asked these at the review. The screen uses the proposed defaults. Gustavo has not answered.

- **Look names:** pt-BR names built from the movement and the colour scheme, e.g. "Nuvens · Marinho e gelo".
- **"Tap = 1":** restarts the preview only. The projector keeps its own phase.

### Open

- Gustavo's approval of the design screen.
- The two questions above, until he answers.
- Ticket 13 listed 5760×1200 and portrait among the export sizes. The card draws Full HD, 4K, HD and
  Projetor. Whether the other two belong on the card is open.
- Microphone beat following stays deferred (ticket 14).

## Tickets

| # | Ticket | Blocked by | Suggested model |
| --- | --- | --- | --- |
| [01](tickets/01-on-air-truth.md) | On-air truth and saved-look safety | Gustavo's go | Opus |
| [02](tickets/02-smooth-preview-and-speed.md) | Smooth preview and speed | 01 | Sonnet |
| [03](tickets/03-use-now-waits.md) | "Usar agora" waits until the look can be drawn | 01 | Opus |
| [04](tickets/04-design-screen.md) | Design screen and approval | Gustavo's go | Opus, with Gustavo |
| [05](tickets/05-kit-slider-row-and-colour-picker.md) | Kit: slider row and colour picker | 04 | Sonnet |
| [06](tickets/06-tabs-and-basico.md) | Tab shell and Básico | 02, 04, 05 | Sonnet |
| [07](tickets/07-camadas.md) | Camadas | 06 | Sonnet |
| [08](tickets/08-cores.md) | Cores | 06 | Sonnet |
| [09](tickets/09-modelos.md) | Modelos | 03, 08 | Opus for the pictures, Sonnet for the view |
| [10](tickets/10-sortear.md) | Sortear | 07, 08, 09 | Sonnet |
| [11](tickets/11-preview-shape-and-lyrics.md) | Preview in the projector's shape, with sample lyrics | 06 | Sonnet |
| [12](tickets/12-typed-bpm.md) | Typed BPM and beats per cycle | 06 | Sonnet |
| [13](tickets/13-export-options.md) | Export options | 02, 04 | Sonnet |
| [14](tickets/14-microphone-beat.md) | Microphone beat following (**deferred**) | 12, and a new decision | Opus, spike first |

## Before a release

On the church computer: 3 movements at the projector's resolution, with the editor open, must hold the
projector's frame rate. Write the numbers here. Only someone at that computer can do it.

## Shared with part 13 (the Fundos panel)

- **"Novo fundo":** 13/03 makes it a button in the Fundos header, on all three tabs. This part owns the
  editor it opens. The way in, `Intent::NewLook` → `open_fundo_sheet`, does not change.
- **Search:** one matcher serves "Modelos…" (09) and the Fundos panel (13/06, 13/08). It lives in
  `crates/patmos/src/app/fundo_search.rs`. Whichever ticket is built first creates it.

## Not verified

The plan came from reading code. The problems in 01, 02 and 03 were not seen in the running app, so
each ticket starts by reproducing them.
