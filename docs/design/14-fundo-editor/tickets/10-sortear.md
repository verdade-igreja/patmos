# 10 Sortear: a random look with locks

Status: done. Gustavo said so on 2026-12-24: build all tickets.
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

Built 2026-12-24. Gustavo said to build all tickets. The PNGs are still waiting for his approval.

- Sortear changes the draft at random within the calm limits from church-backdrop's `randomize`. The projector stays. Name, `grain`, base hue and saturation, `motion`, and the export settings stay. A typed BPM is cleared. One undo step (Ctrl+Z, the same slot as Modelos) gives back the draft from before the last draw.
- Three locks: Movimento keeps the scene and the added movements; Cores keeps the four colours; Ajustes keeps speed, brightness, vignette, zoom and variation of the base. With all three on, Sortear is dimmed and sends nothing. A lock click toggles that lock. Opening the editor or Novo fundo starts with the three locks off.
- The random source is passed in (`Draw`). Tests seed it. The running editor uses xorshift64*, seeded from the clock.
- Tests that failed first: `a_seeded_draw_keeps_locked_groups_and_stays_in_the_calm_limits` did not compile (`randomize` and `Locks` missing). After the port it passes. Also `sortear_changes_the_draft_and_leaves_the_projector`, `undo_gives_back_the_draft_from_before_the_last_draw`, `a_locked_group_never_changes_on_sortear`, `all_three_locks_leave_the_draft_alone`, `with_all_three_locks_on_sortear_is_disabled`. `the_editor_goes_back_saves_and_puts_live` clicks Sortear and the three locks. Fit at 1280×680 and 960×510, pt-BR and en.
- `scripts/view-screenshots.sh fundo-editor` draws the built view with the design fixture. The fixture keeps colours locked, so the middle lock is closed, as in the references.

Look, `fundo-editor-basico-*.png` next to the references:

- Tools row: Modelos…, Sortear, three locks. The middle lock is closed, matching the references. Tickets 06–09 and 11–12 had drawn the three locks unlocked.
- Speed thumb: the reference sits near the left because the draft used a linear stand-in. 16 s on a log 2–60 track sits past the middle. Ticket 06 already noted that.
- Kit `slider_row` value room is the measured widest text, not the draft `VALUE_W` 52. Ticket 05 already noted that.
- Sample lyrics: two lines in Padrão. Ticket 11 already noted that.
- Preview is the projector's shape, 16:9 here because the fixture has no projector. Ticket 11.

Look, other states:

- Cores: Arte completa is unmarked because the fixture look is not a `PALETTE`. Ticket 08 already noted that. Middle lock closed.
- Camadas: scene picker under Add. Ticket 07 already noted that. Middle lock closed.
- Modelos: the tools row is not on that sheet. Layout matches the references.
- Export PNGs are still the draft. The middle lock is closed there too.
- Picker: kit card height. Ticket 05 already noted that.

No control the editor had was dropped. Modelos…, Sortear, the three locks, save and Usar agora stay. Sortear and the three locks now act.

Choices the ticket did not decide:

- Overlay speed is ×1 70 % of the time, else ×2, as in church-backdrop. The ticket says ×1 or ×2.
- A colliding overlay scene is skipped, as in church-backdrop, so a draw can land with fewer overlays than it first picked.
- Base hue and saturation stay: the ticket's Ajustes list does not name them, and church-backdrop does not randomize them.
- Locks live in memory and reset when the editor opens. They are not saved.
- Undo restores the draft and the typed name, the same as Modelos. It does not restore a typed BPM.
- Ctrl+Z is the undo step. There is no notice-bar Desfazer.

Not verified: clicking Sortear in the running operator window; that the projector stays while a draw happens there; Gustavo's approval of the design PNGs. `scripts/check.sh` passed.
