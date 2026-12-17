# 04 Monitors and the Fundos strip: critique of today's screen

Written 2026-12-17, before the design session. It walks Programa, Próximo and the Fundos strip
against [principles.md](../principles.md). The video transport moved into the centre's video card
in part 03, so it is not part of this walk.

The screen is `monitors-today`: `scripts/view-screenshots.sh monitors-today` saves
`target/design/monitors-today/monitors-today-<state>-<lang>-<1080|680>.png`, the whole window with
the part 02 run order and the part 03 centre. The states:

1. `idle`: nothing on air, nothing open.
2. `song`: a song on air, slide 2 of 6, the background "Montanhas" on.
3. `black`: the same, blacked out (F3).
4. `text-hidden`: the same, the lyric hidden (F2).
5. `frozen`: the same, frozen (F5).
6. `auto`: a deck on air with Auto running, 40 % of its time left.
7. `auto-waiting`: the same deck, Auto waiting for the operator.
8. `video`: a video on air; the strip on Vídeos.
9. `announcing`: the song with an announcement on air.
10. `fundos-folded`: the song with the strip folded.
11. `no-projection`: the song with the projector window closed (Ver ▸ Projeção, F7).

The app paints the monitor pictures from the output. The design screen paints a stand-in in the same
rectangles: black, a grey fill where a background is on, the lyric in the standard look, a number
for a deck image and "▶" for a video. Tile pictures are the app's pending fill. The lyrics and file
names are invented.

## Findings

Each finding names the principle, the place, and the smallest change that fixes it.

### Tally: Programa's "AO VIVO" pill is red, and it shows when nothing is on air

- **Place:** every state, top left of Programa (`monitors::overlay`, drawn by `mod.rs` for every
  frame).
- **Today:** the pill uses `tones.danger`, the colour of close and delete. Everywhere else live is
  amber (top bar, run order row, slide card). In `idle` it reads "AO VIVO" over "Nada no ar".
- **Smallest change:** no pill on Programa: the heading "Programa" and the picture say what it is.
  If a mark stays, it is amber and only while something is on air.

### Tally: the amber outline of Programa never turns off

- **Place:** every state (`shell.rs`, the 2 px `emphasis` stroke around the live picture).
- **Today:** Programa has the live outline in `idle` too, so amber no longer tells the operator
  that something is on air. In every other region amber appears only on the live thing.
- **Smallest change:** amber while something is on air; `border.control` when nothing is.

### Visible modes: a closed projector looks the same as an open one

- **Place:** `no-projection` against `song`.
- **Today:** with the projector window closed (Ver ▸ Projeção, F7), Programa still shows the lyric
  with its live outline. The only trace is the tick in the Ver menu. A volunteer can run a whole
  song to an audience that sees nothing.
- **Smallest change:** Programa shows a caption "Projeção desligada · F7" over a dimmed picture,
  and its outline is neutral.

### Standby: Próximo goes black without saying why

- **Place:** `video`, and in the app also an image, an announcement and the last slide.
- **Today:** Próximo is a black rectangle with no caption. It could be broken, loading, or the end.
- **Smallest change:** a caption in the picture, as Programa's "Nada no ar": "Nada depois" or
  "Fim de Manhã no monte".

### Few choices: the strip header holds a four-way encaixe

- **Place:** Fundos header, every state. At 680 it is full: the fold, "Fundos", the playlist,
  Imagens / Vídeos, then Preencher / Ajustar / Esticar / Original.
- **Today:** encaixe is a property of the file (GLOSSARY), set rarely, yet it takes the widest
  control of the strip. Part 03's session already decided it moves to the tile's context menu
  (03-centre/session.md, "Encaixe (Fundos)").
- **Smallest change:** take it out of the header; "Encaixe do arquivo ›" in the tile's menu, as in
  the item menu.

### Few choices: a background goes on air by its own rule

- **Place:** the tiles (`backgrounds::tiles`).
- **Today:** a click selects a tile, a double click puts it on the output, and the right-click menu
  publishes too. The centre (part 03) has one rule for every kind: the header switch "Publicar com
  um clique". The strip ignores it, so the same click does different things a few centimetres apart.
- **Smallest change:** the tiles go through `view::on_air` with the same switch.

### Tally: the chosen tile stays amber when its background is not on the output

- **Place:** `black`, and with "Tirar fundo" (F4).
- **Today:** the tile "Montanhas" keeps the amber outline and name while the output is black or the
  background is hidden. Amber says "on the output" when it is not.
- **Smallest change:** while the output is black or the background hidden, the chosen tile keeps a
  neutral outline and its name, as a run order row does when the output is cleared.

### Glance: video tiles are a large play glyph on black

- **Place:** `video`, the strip on Vídeos.
- **Today:** every video tile is the same triangle on black, so the tiles differ only by their
  11-point names. Task 4 (change a song's background video) is picking by name.
- **Smallest change:** a poster frame for each video, with a small film mark in a corner.

### Still: the strip takes a quarter of the centre at 680, while the right column has room

- **Place:** `song` and `auto` at 680.
- **Today:** the open strip is 175 of the 632 body points under the top bar. The slide grid loses
  its third row and the deck its third. The right column has about 210 points empty under Próximo
  at 680 and 520 at 1080.
- **Smallest change:** a question for the session (below): the strip in the right column, under
  Próximo, as a grid that scrolls.

### Glance: the pills cover the small Programa at 680

- **Place:** Programa at 680 (290 points wide): "AO VIVO" top left and the background name bottom
  left sit over the picture and its lyric.
- **Smallest change:** the background name goes under the picture, in the caption row, where it
  does not cover the output. With the first finding, no pill is left on the picture.

### Glance: "aguardando você" is muted small text

- **Place:** `auto-waiting`, under Programa.
- **Today:** Auto waiting for the operator is the moment the operator must act, and it is written in
  11-point `text.muted`. When Auto runs, a blue bar shows the time left (the Auto key has its own bar
  too).
- **Smallest change:** "Auto aguardando · aperte →" in `text.primary` in the same slot.

## Outside this part

- **Labels change with state** (part 01, the shortcut strip): F3 reads "Esconder tudo" then
  "Mostrar tudo", F5 "Congelar" then "Descongelar". *Dimmed, never gone* says labels never change;
  the lit key is the state. The frozen notice also says "clique em Descongelar", a label that is
  only there while frozen.
- **Frozen is amber** (the notice under Programa): amber is "on the output". Frozen is a mode and
  needs its own row in the colour table (`warm_fill` is the nearest).

## Questions for the design session

1. **Where does Fundos live?** Under the centre as today (full width, one row of tiles), or in the
   right column under Próximo (a grid that scrolls), giving the centre its full height?
2. **Programa's marks:** drop the red "AO VIVO" pill and let the amber outline mean "something is on
   air"?
3. **Próximo:** the same size as Programa, or smaller, to give the right column room for the strip?
4. **Background tiles:** follow the centre's switch "Publicar com um clique"?
5. **Video poster frames:** in scope here (needs a decoded first frame per video), or later?
