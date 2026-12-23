# 14 Fundo animado editor

**Nothing in this part starts until Gustavo says so.** He approved the plan on 2026-12-22 as
"approve, build later". The tickets are written; no design screen and no code exists yet.

What he asked for: a better editor, with all the relevant controls of the church-backdrop project
(`/home/valiati/repos/verdade/church-backdrop`, read at c9baf2c). The engine is not behind: all 82
movements are in Patmos, and it saves and draws almost every setting. The editor does not show them.
Both repos are GPL-3.0-or-later, so code can be ported.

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
