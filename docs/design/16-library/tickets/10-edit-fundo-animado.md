# 10 Work on a fundo animado

Status: open
Blocked by: 04
Design: ../reference/library-new-edit-fundo-pt-br-1080.png, ../reference/library-new-edit-fundo-pt-br-680.png, ../notes.md

## What

Takes the place of the fundo editor's sheet (`view/fundo.rs`, [part 14](../../14-fundo-editor/notes.md)).

- The preview plays on the left. Under it, "Começar de um modelo": the shipped looks in tiles, with "Ver os 136".
- The pane: Nome; Movimento (six pictures, the last "Todos…"); Cores (six); how long one loop takes; Sortear; Ajustes…. The pictures of Movimento are in the colours chosen, and those of Cores in the movement chosen: 12 stills, made on the worker, one at a time.
- In a small window the loop time is in "Ajustes…".
- "Ajustes…" has everything else the sheet has today (layers, glow, vignette, hue, BPM, locks), in the pane, scrolling. List every control here and where it went.
- The words follow [15-ux/36](../../15-ux/tickets/36-fundo-editor-words.md). Work is never lost, as 15-ux/08 has it.
- Editing the one on air does not change the wall until "Usar como fundo".

## Done when

- Tests: every control of the sheet has a place; a model replaces movement and colours and can be undone; Sortear respects the locks; the one on air stays as it was.
- Dragging the loop time stays at the screen's rate, with a video on air.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

2026-12-31 (Claude), first slice: a fundo animado had no "Editar" in the library. It now has one,
in the pane and in the right-click menu, and it opens today's editor (the sheet); Esc comes back
to the library with the fundo still chosen.
What the sheet already has of this ticket: the preview on the left, six Estilo pictures in the
chosen colours with "Ver os 136", the colours as one bar with "Trocar", how long a loop takes,
"Mais ajustes", undo, and the wall changes only on "Usar no telão".
Still to do: the page in place of the sheet; "Começar de um modelo" under the preview; Movimento
and Cores as six pictures each; "Sortear" in the pane; "Criar a partir deste" in the editor.

2026-12-31 (Claude), second slice: "Sortear" is back, beside "Mais ajustes" on the sheet's first
screen. It draws movement, colours and settings, and "Desfazer" brings the look back. The editor
redesign of 14-fundo-editor had dropped it and its three locks; this ticket asks for it again.
The locks did not come back: "Sortear respects locks" is open.

2026-12-31 (Claude), third slice: "Começar de um modelo" is under the preview of the sheet, with
ready looks taken evenly from the list: two rows of four at 1920x1080, one at 960x510 (whole rows
only, so nothing is cut). Choosing one is undoable. "Ver os 136" stays where it was, beside Estilo.

2026-12-31 (Claude), fourth slice: "Cores" on the sheet's first screen is five schemes drawn on
the chosen movement, then "Todas…" (the sixteen schemes and the four colours), in place of the one
bar. The draft's own colours take a place when they are not among the five.

2026-12-31 (Claude), fifth slice: the locks are back, as three switches under "Mais ajustes" →
Ajustes ("Ao sortear, manter": Estilo, Cores, Ajustes). With all three on, "Sortear" is dimmed.
They hold while the app is open.

2026-12-31 (Claude), what is left, read off the two reference PNGs. Build it in this order; none
of it is started.

1. Saving. The references show "Salvo" in the header and no "Salvar" or "Salvar como novo": the
   edit is kept as it is made, and "Variação" makes the copy. Decide and test first: a shipped look
   cannot be overwritten (`Book::overwrite` refuses stock), so the first change to one has to make a
   copy; and check that keeping a change to the look on air does not change the wall.
2. The page (`view::Page`, header "Biblioteca") in place of `Sheet::Fundo`, in all the places that
   open the sheet (library, backgrounds strip, Settings, undo), with Esc and "Desfazer".
3. The pane: Nome field; Movimento 3x2 with "Todos…" last; Cores 3x2; the loop time (in "Ajustes…"
   at 1280x680); Sortear and Ajustes…; "Criar a partir deste"; "Usar como fundo" at the foot.
   "Todos…" has no screen yet: today the other movements are only in Camadas.
4. Under the preview: the line "Prévia. O projetor não muda enquanto você edita.", then "Começar de
   um modelo" with "Ver os 136" (4x3 at 1920x1080, 2x1 at 1280x680).

Neither reference covers 960x510, which the fit test asks for.

2026-12-31 (Claude), sixth slice: "Editar" on a fundo in the library now opens a page, not the
sheet. It has no "Salvar": a change is written once the mouse is up and no box has the keys, and
on leaving; a shipped look gets one copy on its first change; the wall has its own copy and stays.
Where every control of the sheet went:

- preview, "Mostrar letra de exemplo": under the preview.
- Estilo (five, then "Todos…" which opens Camadas), Cores (five, then "Todas…"), Nome, Sortear,
  Velocidade (the loop time), "Usar como fundo": the pane.
- "Começar de um modelo", "Ver os 136": under the preview.
- Brilho, the loop time, vignette, dither, BPM, beats, tap, the locks, the sixteen schemes, the
  four colours, the layers, "Exportar vídeo…": "Ajustes…", in the pane, with "Voltar".
- "Desfazer": beside "Biblioteca". "Salvar" and "Salvar como novo": gone.

Then added: the "Salvo" mark, "A prévia não muda o projetor." over the preview's foot, "Criar a
partir deste" (Imagem, Vídeo, Variação) when the pane is tall enough. A variation is stored at its
first change, since the book holds one of each picture; for the same reason the page never saves
over an entry it did not open.

Differences from the references and what is open: the ready looks have their names on the
picture, not under it; the export button is beside "Voltar" under "Ajustes…". The sheet still
opens from the backgrounds strip and Configurações (ticket 11). Frame rate while dragging with
video on air is not measured: it needs real hardware.
