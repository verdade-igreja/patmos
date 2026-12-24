# 06 Tab shell and Básico

Status: done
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

Built 2026-12-24. Gustavo said to build from the design screen; the PNGs are still waiting for his approval.

- `editor` in `view/fundo.rs` is the tab shell: kit `segmented` Básico / Cores / Camadas, `COL_W` 420, preview in a reserved 16:9 area, lyrics switch, caption, Modelos… / Sortear / three locks, bottom row as today. The sheet and Configurações > Fundo animado share it. The way in did not change. Configurações keeps the back button and title; the sheet chrome holds the title (`fundo-edit-title`) and Fechar.
- Básico: kit `Select` of the 82 scenes with wrap prev/next; brightness 0–1; speed 2–60 s logarithmic with the seconds shown; vignette 0–1; grain 0–8; name. A loop outside 2–60 sits at the end and keeps its seconds until the slider moves. The open tab and the lyrics switch are in memory only; the editor opens on Básico.
- Until 07 and 08, Cores holds today's two swatch rows and Camadas today's Movimentos list.
- Pack scenes 20–81 have pt-BR and en names in the catalogs.
- Tests: `every_scene_has_a_pt_br_name` failed before the catalog keys and passes after. Fingerprint open+save at 1 s and 90 s already passed (opening did not clamp) and stays as a regression. Each Básico control changes only its own draft field; the projector stays until Usar agora. Chrome rectangles match on every tab. Fit at 1280×680 and 960×510, pt-BR and en, sheet and settings page.
- `scripts/view-screenshots.sh fundo-editor` draws the built view for `basico`, `cores`, `camadas-1` and `camadas-3`. `modelos`, `picker` and `export` still draw the draft.

Look, `fundo-editor-basico-*.png` next to the references:

- Speed thumb: the reference sits near the left because the draft used a linear stand-in at 0.24. 16 s on a log 2–60 track sits past the middle. Explained: ticket 06 and kit `slider_row` put 2 s on the left.
- Middle lock: the design fixture has colours locked, so the reference shows a closed lock. This ticket draws the three locks unlocked and sends nothing. Ticket 10 owns the locks.
- Kit `slider_row` value room is the measured widest text, not the draft `VALUE_W` 52. Ticket 05 already noted that.
- Sample lyrics are a kit title over the stand-in picture, not the modelo de letra. Ticket 11 owns the real sample.
- BPM, beats and Tap = 1 are drawn empty and send nothing. Ticket 12 owns them.
- Modelos…, Sortear and the locks are drawn and send nothing. Tickets 09 and 10 own them.
- Preview stays 16:9. Ticket 11 owns the projector's shape.

Look, other states (this ticket's Design line lists only the basico PNGs):

- Cores still shows today's two swatch rows, not the 16 schemes and three lights. Ticket 08.
- Camadas still shows today's Movimentos list, not pick-one plus strength/zoom/…. Ticket 07.
- Modelos, picker and export PNGs are still the draft.

Choices the ticket did not decide: BPM/lyrics/Modelos/Sortear/locks drawn so the basico screenshots can be compared; English pack names follow the pack files; Configurações editor keeps Fundos + title; sheet title is `Todos os ajustes: {name}`.

Not verified: clicking through the running app; the projector while dragging; Gustavo's approval of the design PNGs.
