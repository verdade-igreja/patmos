# 10 Sortear: a random look with locks

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 07, 08, 09
Suggested model: Sonnet
Design: ../reference/fundo-editor-basico-*.png (made by 04), ../notes.md

Sortear sits on the tools row with Modelos… and three lock icons (movement, colours, settings).
With all three locks on, Sortear is dimmed.

## What

"Sortear" changes the draft at random, within calm limits. The projector does not change.

- Three locks, each keeps its group as it is:
  - **Movimento:** the scene and the added movements.
  - **Cores:** the four colours.
  - **Ajustes:** speed, brightness, vignette, zoom and variation of the base.
- Limits from `randomize` in church-backdrop's `src/app.rs`: loop 5–16 s in whole seconds, brightness
  0.65–0.9, vignette 0.2–0.45, zoom e^(−0.3…0.35), variation 0–100. Added movements: none 40 % of the time,
  else mostly one, sometimes two; from the sparse scenes (07), never the same scene twice; strength
  0.35–0.8, zoom e^(−0.2…0.3), hue ±60° half of the time, speed ×1 or ×2. So never more than 3 movements.
- Colours: 60 % one of the 16 schemes, else a made-up set as in church-backdrop.
- The name, `grain` and the export settings never change. One step of undo, the same as in Modelos (09).
- The random source is passed in, so tests can seed it.

## Done when

- A seeded test over many draws: a locked group never changes, every value stays in its limits, and there
  are never more than 3 movements.
- Undo gives back the draft from before the last draw.
- With all three locks on, the button is disabled.
- Fit: the view's fit test passes at 1280×680 and 960×510, in pt-BR and en.
- Look: `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. Open each
  reference next to its new PNG and list every difference below, each fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
