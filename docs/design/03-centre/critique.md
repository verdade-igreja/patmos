# 03 Centre: critique of today's centre

Written 2026-12-16, before the design session. It walks today's centre against
[principles.md](../principles.md). The screen is `centre-today`:
`scripts/view-screenshots.sh centre-today` saves
`target/design/centre-today/centre-today-<state>-<lang>-<1080|680>.png`. Each PNG is the whole
window, with the part 02 run order, so the centre is seen in place. The states:

1. `nothing`: the run order with nothing open.
2. `song-quick`: a song open in Rápido, slide 2 on air.
3. `song-preview`: the same song in Normal, slide 4 chosen while slide 2 is on air.
4. `song-graph`: Rápido with the graph shown.
5. `deck`: a deck of nine images, image 3 on air.
6. `video`: a video on air, playing at 1:23 of 4:10.
7. `image`: an image open, not on air.
8. `announcement`: an announcement open, not on air.

The lyrics and titles are invented. The pictures (slide preview, deck thumbnails, monitors) are
painted by the app, not the view, so they are empty grey here. Hover, drag, search and the
editors cannot be shown in a still; they come from the code (`view/centre/`, `view/viewer.rs`,
`view/transport.rs`).

## Findings

Each finding names the principle, the place, and the smallest change that fixes it.

### Few choices: four ways to put something on air

- **Place:** every state.
- **Today:** a song goes on air with a click (Rápido) or with a green "Ao vivo" button (Normal).
  A deck image goes on air with a click on its card. A video, an image and an announcement go
  on air with "Publicar", and a video also with play in its transport. "Publicar" sits in the
  same row as the encaixe buttons and looks like one of them.
- **Smallest change:** one verb and one place for "put this on air" across every kind, for
  example an "Ao vivo" button in the same corner of the centre, with Rápido as the only shortcut.

### Tally: three colours for "on air" in one window

- **Place:** the slide card (states 2–4), the deck card (state 5), the "Ao vivo" button (state 3).
- **Today:** the top bar and Programa use amber for live. The slide card's "AO VIVO" tag and the
  "Ao vivo" button are green. The deck card on air is blue, the colour of selection, so image 3
  on air looks the same as an image that is only selected.
- **Smallest change:** amber for anything on air, the same outline and tag as the part 02 run
  order row. Blue stays selection only. Green stays "done".

### Tally: in Rápido the live slide and the selected slide are one blue block

- **Place:** state 2, slide 2.
- **Today:** the selected fill (blue) covers the card, and the live mark is a small green tag in
  its corner. From across the room the operator sees "selected", not "on air".
- **Smallest change:** with the amber outline from the previous finding, live reads first; the
  selection keeps only its fill.

### Glance: the slide list is narrow and the centre's middle is empty

- **Place:** states 2–4.
- **Today:** the slide list is about 350 points wide at 1080 and 200 at 680, so two-line slides
  wrap to three ("Luz da manhã sobre o / monte"). To its right, an area of about 850 × 700
  points shows the preview picture, which repeats what Programa and Próximo already show.
- **Smallest change:** give the list the width. If the preview stays, make it no larger than a
  monitor. **Decide in the session** whether the centre needs its own preview at all.

### Few choices: "Próximo" twice, plus "Anterior"

- **Place:** states 2–4: the "Anterior" and "Próximo" thumbnails under the preview, and the
  "Próximo" monitor in the right column.
- **Today:** the next slide is shown twice in one window, at two sizes.
- **Smallest change:** drop the centre's thumbnails; the next slide is the right column's job
  (part 04).

### Visible modes: Normal and Rápido look like content, not a mode

- **Place:** the top of the song centre, and the sentence "Clique: vai para o telão" in state 1.
- **Today:** the mode is two buttons beside the text model picker, and they move down when the
  graph is shown (state 4 versus state 2). The sentence that explains the mode shows only when
  nothing is open, when it means nothing.
- **Smallest change:** the mode in one fixed place that does not move with the graph, and shown
  whatever is open, because it decides what every click does.

### Still: the graph pushes the song centre down

- **Place:** state 4.
- **Today:** showing the graph moves the mode buttons and the preview down by about 260 points.
  The song title appears only when the graph is on.
- **Smallest change:** a fixed header row for every item (icon, title, the item's actions), and
  the graph in a band whose space is reserved or taken from the preview, never from what is
  above it.

### Recognition: the song has no title until the graph is on

- **Place:** states 2–3.
- **Today:** a deck, a video, an image and an announcement start with an icon and a title. A song
  starts with the mode buttons. The title is in the top bar only while the song is on air.
- **Smallest change:** the same header row for a song as for the other kinds.

### Dimmed, never gone: a remove "×" on every deck image, at rest

- **Place:** state 5.
- **Today:** each deck card carries a remove button in its corner during the service. A miss on
  the card a few points off removes an image from the deck.
- **Smallest change:** remove only in the run order's Montar mode (part 02), or only from the
  card's menu.

### Still and Glance: the deck grid floats in the middle and is cut at 680

- **Place:** state 5, both frames.
- **Today:** the grid is centred vertically, so it leaves about 300 points empty above it at 1080.
  At 680 the second row is cut in half, and the empty space above remains.
- **Smallest change:** the grid starts under the header and scrolls.

### Few choices: two rows of the same four encaixe buttons

- **Place:** states 5–7: the item's "Preencher · Ajustar · Esticar · Original" row and the
  Fundos strip's row of the same four words, about 40 points apart.
- **Today:** they apply to different things (the item, the background) with nothing that says so,
  and each has its own choice lit (Ajustar above, Preencher below).
- **Smallest change:** move the item's encaixe into its menu or settings; it is set once, not
  during the service. The Fundos strip is part 04, but the overlap is decided here.

### Dimmed, never gone: "Despublicar" is a dimmed twin of "Publicar"

- **Place:** states 5–7.
- **Today:** two buttons side by side, one always dimmed. The same issue part 02 fixed on the
  announcement row.
- **Smallest change:** the same pattern as part 02: one action place, with the live mark beside it.

### Five minutes: the video's end choice is three wide buttons

- **Place:** state 6.
- **Today:** "Voltar ao fundo · Repetir · Manter último quadro" is set per video, before the
  service, but shares the transport row with play and volume.
- **Smallest change:** move it to the video's menu, with the current choice as a small label by
  the clock.

### Standby: the hint when nothing is open is out of date

- **Place:** state 1.
- **Today:** "Use o + de uma seção do roteiro para adicionar músicas ou mídia." Part 02 replaced
  the section "+" with the "Adicionar" row. The hint is a small bold line, and the click-mode
  sentence sits 850 points away on the same line.
- **Smallest change:** "Escolha um item do roteiro." in the middle of the centre, and the add
  hint left to the run order's own empty state.

### Glance: the announcement text is a single line

- **Place:** state 8.
- **Today:** the text is drawn on one line across the centre. A longer announcement is cut
  with "…", so the operator cannot read what will be shown.
- **Smallest change:** draw it as the output will show it, inside a 16:9 frame, wrapped.

## What holds

- Every centre keeps its regions: a long title, a live change or a selection moves no control.
- The slide cards show the section name and number, and the lyric is readable at both sizes.
- The video transport is a familiar player: play, restart, seek, clock, volume.
- A dimmed control keeps its place (F2, F4 and Auto when they do not apply).

## Questions for the design session

1. Does the centre need its own big preview, or is the right column's Programa and Próximo
   enough? This decides the song centre's layout.
2. One "go live" verb for every kind: is it "Ao vivo"? And does Rápido stay, as a mode for
   songs only, or for every kind?
3. Where does the graph live: a band in the centre, a fold under the slide list, or a sheet?
4. The item's own settings (encaixe, end of video, text model, seconds per image): in the
   centre, or in the item's menu, set during Montar?
5. Are deck images edited (add, remove, reorder) here, or only in Montar?
