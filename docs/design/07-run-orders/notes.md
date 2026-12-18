# 07 Run orders: one "Roteiros" page

Pre-approved by the owner on 2026-12-18 ("I am pre-approving them"). It is drawn from the
wireframe `wire-run-orders` ([wireframes/notes.md](../wireframes/notes.md)). The page is the
real view: `crates/patmos/src/app/view/run_setup/orders.rs`, rendered by the screen
`today-panels` (states `run-new` and `run-open`).

## The choices (pre-approved)

- **One page.** "Roteiros" replaces "Novo roteiro" and "Usar roteiro anterior". The Roteiro
  menu has two entries: Roteiros and Modelos de roteiro. `EventTab::Open` stays for saved
  state and shows the same page.
- **The list on the left.** "Próximos" (today and later, soonest first) over "Anteriores"
  (newest first). The open run order is amber with the "aberto" tag. A click opens a run
  order; its right-click menu has Abrir and Copiar. Free run orders are not listed.
- **The form on the right.** Start cards (the templates with their sections, "Em branco", and
  the copy card), "Editar modelos…" (opens Modelos de roteiro), then Dia, Horário and Nome.
- **Run orders have a time.** A new `events.time` column (`HH:MM` or empty). The list shows
  "hoje · 09:00".
- **Dia is a stepper** (‹ hoje · dom 27 dez ›), not the wireframe's text field. A volunteer
  cannot type a wrong date, and there is no date parsing.
- **Horário** is a segmented control of the template's times (for Em branco and a copy, all
  the templates' times) plus "Outro" with an `HH:MM` field. An empty Outro is "no time".
- **Defaults follow the start.** A template brings its first time, the next day that time
  comes, and its name. A copy brings its source's time and name. Em branco gives today and the
  day's name. Once typed, a name stays when the start changes. The day and the time reset.
- **Copy is a card that waits.** The last card is always drawn, so nothing moves. It is muted
  ("Copiar um roteiro / botão direito num roteiro da lista") until a run order is copied from
  the list, then it reads "Cópia de <nome>" and is chosen.
- **The hint differs from the wireframe.** It is "O novo roteiro fica aberto no lugar do
  atual.", not "O roteiro aberto segue no ar.". While something is live, creating or opening
  still asks first and ends what is live on yes.
- **Enter** creates when the form is ready and no menu is open.

## References

| Reference | State |
| --- | --- |
| `reference/run-orders-template-<lang>-1080.png` | Domingo chosen, 18:00, today |
| `reference/run-orders-copy-<lang>-1080.png` | Copy of Noite de natal, Outro 19:30 |

## Layout

- The list is `min(34 %, 380)` wide, then a divider, then the form.
- List rows are 52 tall. Cards are 64 tall, up to three across (220 minimum).
- Fields: a 96 label column. Dia is 168 between two square buttons. Horário cells are 88.
  Outro is 96. Nome is 380.
- The foot holds the hint on the left and "Criar roteiro ↵" (220) on the right.
