# 01 Shell: the two bars

Asked and approved by the owner on 2026-12-17: "we need to have a thin bottom bar and move the
major shortcut commands from the top header down below. They are making the app very ugly."

- **Draft:** `crates/patmos/src/app/design/bars.rs`, screen `bars`, states `live`, `frozen`
  (F5 lit) and `nothing-open`. The real frame is drawn between the two draft bars; only the bars
  are draft.
- **References:** `reference/bars-<state>-<lang>-<1080|680>.png`.
- **Ticket:** [06-bars.md](tickets/06-bars.md).

## Decisions

1. **The top bar is thin and quiet.** It is 36 points tall (was 48) and holds only "Patmos", the
   menus and the amber "AO VIVO" pill with the live title and "2 / 3". Under 1600 points the
   menus fold into "Menu", as today. The F-keys leave it.
2. **A thin bottom bar holds the commands.** It is 32 points tall and runs the full width of the
   window, on `surface.panel`.
   - Under the run order: the checklist ("Checklist", the progress track, "2 de 5"). It leaves
     the foot of the run order, whose list now runs down to the bottom bar. Its open list floats
     up from the bar.
   - From the centre column's left edge: F1 to F6 on one line, each a small key cap (24×18)
     and its word in `TextRole::Small`, 16 points apart. A key that would do nothing now is
     dimmed. A key that is on (F5 while frozen, reading "Descongelar") has a blue cap.
3. **Auto is hidden.** The owner is not developing Auto now. It gets no button, and the A key
   does nothing. The code stays, behind one switch that is off by default, like the graph.

## What changes

- The body (run order, centre, monitors) loses 20 points of height: 12 back from the top bar,
  32 to the bottom bar. Everything still fits at 1280×680.
- **The scale stays tied to the window.** `window_metrics` reads the whole window, never the
  body between the bars. The draft had to let the frame shrink by 3 % (it lays the frame out
  in a smaller rectangle), and the build must not.
- The menus in the top bar keep today's entries. The four-root menu from the wireframes
  (Roteiro, Biblioteca, Configurações, Ver) is drawn in the 1080 references but comes with
  part 06. Built on 2026-12-18: Biblioteca's menu holds Músicas, Slides, Mídia, Anúncios, then
  Criar nova música, Criar nova versão and Modelos de letra.

## Open

- The bars on macOS with the native menu: the top bar keeps the space for the window buttons
  (`left_inset`), as today.
