# 06 Tab shell and Básico

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 02, 04, 05
Suggested model: Sonnet
Design: ../reference/fundo-editor-basico-*.png (made by 04), ../notes.md

The right column is `COL_W` 420 (today's editor uses `EDIT_W` 380). Speed shows the seconds. BPM,
beats and "Tap = 1" sit on this tab (ticket 12).

## What

`editor` in `crates/patmos/src/app/view/fundo.rs` gets a kit `segmented` with Básico, Cores, Camadas, and
Básico is built. The data comes from `plugins_page` in `app/settings.rs` and `State` in
`crates/patmos/src/backdrop.rs`.

- **Where it shows:** the sheet (`Sheet::Fundo`) and Configurações > Fundo animado share this view. Both get
  it. The Fundos strip's "Novo fundo" and "Editar…" open the sheet; part 13 (13/03) turns "Novo fundo" into
  a header button with the same `Intent::NewLook`. Do not change the way in.
- Until 07 and 08 land, Cores holds today's two swatch rows and Camadas today's "Movimentos" list, so
  nothing is lost.
- **Básico:**
  - Movement: the kit `Select` of the 82 scenes, with previous / next arrows that wrap.
  - Brightness 0–1.
  - Speed: 2 to 60 s a cycle, logarithmic, with the seconds shown (today `LOOP_MIN` 4 to `LOOP_MAX` 40,
    linear). Faster than 2 s flickers.
  - Dark edges: `vignette` 0–1. Band smoothing: `grain` 0–8.
  - Name.
- A recipe outside a slider's range shows at its end and keeps its value until the slider moves.
- The open tab is in memory only; the editor opens on Básico.
- **Names:** the 62 pack scenes (`plugins-scene-20` to `plugins-scene-81`, order of `packs/pack_*.txt`) get
  pt-BR and en names. Today they fall back to English.

## Done when

- The preview, the tabs and the bottom row keep the same rectangles in every tab.
- Opening a look and saving it unchanged leaves its fingerprint the same, also with a loop of 1 s and of
  90 s.
- A test fails when any scene has no pt-BR name.
- Each control changes only its own field of the draft. The projector does not change until "Usar agora".
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
