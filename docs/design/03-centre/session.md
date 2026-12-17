# 03 Centre: design session

Answers to the [critique](critique.md)'s questions, 2026-12-16.

1. **Preview:** none for now. Programa and Próximo on the right are enough.
2. **Going on air:** one rule for every kind of item. There is no "Publicar" button: after
   seeing variants A and B, the owner judged that volunteers would aim at the button instead of
   the slide. The header holds a switch (track and knob, the kit's `Switch`) with the fixed label
   **Publicar com um clique**: off by default (double click, neutral), lit blue when on. A
   button-shaped toggle whose label swapped was tried and dropped: unclear whether it was
   pressed, and labels never change with state. Enter follows the switch: off, the first Enter
   selects and the second puts it on air; on, one Enter does. A hint icon next to it says so. "Ao vivo" is no longer a button but an
   amber badge on what is live.
3. **Graph:** out of scope for this part, hidden by default.
4. **Item settings:** a blind review by a separate agent; the owner takes its recommendation.
   See below.
5. **Deck images:** added, removed and reordered in the centre too, not only in Montar.

## Item settings (from the blind review)

Every item setting moves into the item's own menu. The centre surface keeps only what acts on the
output now.

- **One item menu, two ways in:** the run order row's "⋯" (right click in Rodar), and a "⋯" in the
  centre header, always drawn, dimmed when nothing is open. Same menu, same code.
- **Encaixe (item):** "Encaixe ›" submenu, four radio entries. Encaixe is stored on the file
  (GLOSSARY), so the submenu says it applies to the file wherever it is used.
- **Encaixe (Fundos):** the background tile's context menu; it leaves the strip header.
- **Ao terminar (video):** item menu, radio submenu. The transport shows the current choice as a
  fixed-width read-only caption.
- **Modelo de letra (song):** item menu, "Modelo de letra ›".
- **Tempo por imagem, Repetir no fim (deck):** item menu, a value (5 s / 10 s / Outro…) and a
  check. Starting and stopping is the top bar's "Auto".
- **Renomear (deck):** item menu.
- **Stays in the centre:** volume, play/pause/restart/seek, the deck grid zoom.

Rule for future settings: what acts on the output now lives on the centre surface in a fixed
slot; what describes how an item behaves goes in the item menu with its current value checked; if
it decides what the output does next, the centre also shows its value as a read-only caption.
The centre looks the same in Montar and Rodar.

Risk to check after the build: volunteers may not think to open "⋯" for the end action or the
deck seconds. Try it with two volunteers before freezing.

## Variants

Screen `centre` (`view/centre_design.rs`, `design/centre.rs`), drawn over today's window. Its
states show the song with the switch off (a slide selected, another live), on (the selection is
the live slide) and both with the hint bubble open. Only the 1920×1080 frame is drawn for now.

Variants A ("Publicar" in the header) and B ("Publicar" on the selected card) were drawn first
and dropped for the switch above.
