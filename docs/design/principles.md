# Patmos UI principles

The doctrine every Patmos screen is judged against. Each principle has a leading word: use it in
critiques, tickets and commit messages so the same idea is named the same way everywhere.

The operator is a **volunteer in a dark room, during a live event, with an audience watching the
result**. Patmos is closer to a control-room console than to an office app. Design for that
person, not for a designer at a desk.

## The asymmetry

A mistake on the **output** is public, and the audience sees it at once. A mistake in the
operator window is private and cheap. Every decision follows from this:

- What reaches the output is **deliberate and predictable**: the operator can say what a press
  will do before pressing.
- Everything else (browsing, opening, selecting, searching) is **cheap and forgiving**: it never
  touches the output, and it can be undone or abandoned without asking.
- **Recovery** is always one key away: "Preto" (B) works in every state, from every source,
  including during recording. Never design a state where the operator cannot black out.

## Principles

**Still.** The layout changes only when the operator asks (a toggle, a collapse). Selecting
something, putting it live, a long title, a notice or an editor never moves or resizes a region.
Muscle memory is the operator's main tool, and a button that moved is a wrong click on the
projector. Lists scroll inside their region; long text is ellipsized.

**Dimmed, never gone.** A control that cannot be used is dimmed in place, still readable, and
sends nothing. It never disappears, and nothing slides in to replace it. Labels never change
with state: "Tocar" and "Pausar" are two buttons, not one that swaps.

**Dark cockpit.** When everything is normal, the screen is calm grey (from the aviation and
ISA-101 high-performance HMI practice: grey by default, colour only where it carries state).
Colour is never decoration. Each colour means one thing everywhere:

| Meaning | Theme slot | Where it shows |
| --- | --- | --- |
| On the output (live) | `emphasis` (amber) | run-order row, slide card, monitor, top bar, video bar |
| Selected, focused, toggle on | `accent`, `border.focus` (blue) | selection outline, lit toggles |
| Output blacked or text/background hidden | `black_text`, `warm_fill` | "Preto", "Esconder letra/fundo" |
| Disabled | `text.disabled` | every dimmed control |
| Close or delete | `tones.danger` (red) | "Fechar", delete, stop on air (ui-guidelines.md, §1) |

The slots are fields of `Theme` in `crates/patmos-kit/src/theme.rs`. A new meaning needs a new
slot and a row in this table. Every colour is paired with a mark
that is not colour (a dot, a key cap, an outline, a word), because about 1 in 12 men cannot rely
on red against green or amber.

**Tally.** What is on the output is findable at a glance, from any region, with "Ao vivo"
hidden: the same live mark on the run-order row, the slide card, the section button, the top bar
("No ar: …") and the video bar. Broadcast switchers settled this decades ago with tally lights
(red is on air, green is ready); Patmos uses one live colour the same way.

**Standby.** The operator always knows what the next press will do (from QLab, where GO fires
the cue "standing by" and shows its notes). The click-mode text ("Clique: vai para o telão" or
"Clique: mostra na prévia"), the next slide's position after the live one, enabled or dimmed
"Próximo": each answers "what happens if I press now?". A screen that leaves this unanswered
fails, even if it looks fine.

**Five minutes.** A volunteer must run an event after about five minutes of explanation, on a
1366×768 laptop, with mouse and keyboard. The eight tasks below are the test, in their priority
order. What those tasks do not need lives one level down (a page, a "⋯" menu,
"Configurações"), never on the operating surface. The incumbents fail here: ProPresenter
reviewers keep naming feature overload and confusing prompts as what defeats volunteers.

The tasks that must be near obvious, in priority order:

1. Move through slides and jump to another section.
2. Clear the output or make it black.
3. Play a video on the output.
4. Change a song's background video.
5. Put a song that is not in the run order on the output.
6. Fix lyrics live.
7. Build the run order.
8. Add a song by pasting lyrics.

**Recognition.** The operator recognises; they do not recall. Rail icons carry names. Every
command button shows its key cap, so the keys teach themselves and the fast path is visible
from the slow one. Sections show their number and name ("1  Verso").

**Big and fixed.** The most frequent commands ("Anterior", "Próximo", "Preto") are the
largest targets and sit at fixed places (Fitts's law: time to hit depends on distance and size).
Rare and destructive commands are smaller and further away, often behind "⋯".

**Few choices.** Each region offers few choices at once (Hick's law: decision time grows with
the number of options). Prefer one clear default with the alternatives one click away over a
row of equal buttons.

**Visible modes.** Every mode that changes what a click or a key does is visible while it is
on: preview mode, a busy centre (editor or recording), "Usar em todas", "Auto". A hidden mode is
a mode error waiting to reach the projector.

**Glance.** The operator reads the screen from arm's length in a dark room, between other
tasks. Body text at least `TextRole::Body` (13), small text at least `TextRole::Small` (11), contrast at
least 4.5:1 for text against its fill (WCAG AA), and nothing that carries meaning in a thin
grey on grey. The dark theme is for the room, not for style.

**Calm motion.** The operator UI does not animate for show. Motion is a signal: the Auto
countdown bar, a state fade of at most about 150 ms. Anything that moves draws the eye away from
the event.

**Instant.** Speed is part of the UX, and comes before the number of features. Every
operating action shows its result in the next frame. No spinner, progress dialog or blocking
load on the operating path; slow work runs off the UI thread and shows its state in place.

**One widget per kind.** Every button, row, card or tile is a widget from
`crates/patmos-kit/` (`Button`, `IconButton`, `ChoiceGrid`, `Menu`, `Field`, `confirm`, `sheet`). A source test fails on a stock egui button, modal or combo box in `app/`. Consistency is what lets a volunteer generalise from one screen to
the next. A screen that needs a new look needs a new kit widget, not a local copy.

## Critique walk

To review a design screen or a built view, open its PNGs (plan.md, "The workflow"), go through
every row and write down each failure with the principle's leading word:

1. **Tasks.** For each of the eight tasks, the path from the screen: number of clicks, every
   place a volunteer could hesitate, and anything that could reach the output by mistake.
2. **States.** Nothing open, song open, slide live, video live, editor open, long title, and
   preview mode on: nothing moves between them (**still**), and the live item is findable in
   each (**tally**).
3. **Every control.** Its enabled and dimmed look, its key cap, its label in pt-BR and English
   at 1280×680 and at scale 0.75 (960×510), and what a press does now (**standby**).
4. **Colour.** Every colour on the screen is in the table above and has a mark besides colour.
5. **Recovery.** From every state: one key blacks out, and Esc leaves the state. Each press of
   Esc closes one thing, the one on top: (1) a dialog; (2) an open popup, menu, the checklist
   or the slide search; (3) an inline edit (a section's name, a slide's text), which is cancelled; (4) a card or view
   inside a sheet or page (a background preview, the colour picker, Modelos); (5) the sheet;
   (6) a search with text in it, which is cleared; (7) the page, asking first if there are
   unsaved changes; (8) the expanded Fundos strip; (9) several rows chosen in the run order.
   A text field in a sheet or page is not a layer: Esc there leaves that sheet or page, as
   "Voltar" does. On the initial screen Esc does nothing, and it never changes the output. While
   timings are recorded Esc cancels the recording.

The walk is done when every task, state and control above has been looked at, and each finding
names a principle, a place and the smallest change that fixes it.

## Sources

- ISA-101 and high-performance HMI (grey by default, colour for abnormal states, situational
  awareness): <https://control.com/technical-articles/going-gray/>,
  <https://blog.isa.org/the-high-performance-hmi>,
  <https://new.abb.com/power-generation/in-control/01-2016/the-key-to-operator-effectiveness>
- Broadcast tally (red program, green preview, one click to preview, two to program):
  <https://helpguide.sony.net/pro/m2l-x/v1/en/contents/live_operation.html>,
  <https://help.chyron.com/hc/en-us/articles/26248463952660-04-Video-Switching>
- QLab GO and standby: <https://www.scribd.com/document/531056261/QLab-4-Reference-Manual>
- What volunteers struggle with in ProPresenter:
  <https://www.capterra.com/p/170172/ProPresenter/reviews/>,
  <https://www.g2.com/products/renewed-vision-propresenter/reviews>
- FreeShow output previews (status dots, locked outputs): <https://freeshow.app/docs/output>
- Fitts's and Hick's laws, recognition over recall, visible modes: standard HCI (Nielsen's
  heuristics; Norman, *The Design of Everyday Things*; Raskin, *The Humane Interface*).
