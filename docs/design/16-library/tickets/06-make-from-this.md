# 06 Make from this, and what goes with what

Status: open
Blocked by: 04, 05
Design: ../reference/library-new-fundo-pt-br-1080.png, ../reference/library-new-made-pt-br-1080.png, ../notes.md

## What

- "Criar a partir deste" in the pane. Fundo animado: Imagem, Vídeo, Variação. Image: Slides, Letra. Video: Letra. Lyrics: Nova versão. Slides and announcements: Cópia.
- The image is the look at `Stills::PHASE`, at 1920×1080. The video is the export the fundo editor has today, and shows how far it is on its own tile. Both go into the library by themselves, with no file dialog; "Exportar…" to a folder is in the item's "⋯".
- What was made is chosen on the wall, and the notice says so with "Desfazer". Undo takes away the item and its file.
- The library stores where a made file came from: a column on `media` for the fundo animado it was made from, empty for files that exist now. Not deleted with its origin.
- "Ligado a": what it was made from, what was made from it, the songs and slides that use it. A click chooses that item. Nothing linked: no heading.

## Done when

- Tests: each action; undo of each; a restart in the middle of a video export leaves no half file in the library; an origin deleted; links both ways.
- Exporting a video with something on air drops no frame, measured as docs/speed.md says.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

2026-12-31 (Claude), first part: a fundo animado has "Criar imagem" in the pane (1920×1080 at
`Stills::PHASE`, painted on a worker). The image comes into the library under the fundo's name, is
chosen on the wall, and "Desfazer" takes it and its file away. Still to do: Vídeo and Variação,
the actions of the other kinds, where a made file came from, "Ligado a", "Exportar…".

2026-12-31 (Claude): "Variação" opens the editor on a new fundo that starts as the chosen one;
"Salvar" cannot write over the first. The two buttons read "Imagem" and "Variação".

2026-12-31 (Claude): "Vídeo" runs the editor's export (with the sizes chosen there) into the
library; the button shows how far it is, and only a finished file comes in. Still to do: the
progress on the tile, the frame measure with something on air.

2026-12-31 (Claude): a picture has "Slides" (slides of that one picture, under its name) and
slides have "Cópia"; both with "Desfazer". Still to do: "Letra" from a picture or a video,
"Nova versão", "Cópia" of an announcement.

2026-12-31 (Claude): a picture or a video has "Letra": "Nova música", and the saved song keeps the
file behind it (there is no "Desfazer"; the song is deleted as any other).

2026-12-31 (Claude): lyrics have "Nova versão" (the song page on a copy of the first version) and
an announcement has "Cópia" with "Desfazer". All the actions of "What" exist now.
The announcement's "Cópia" is in the pane of "Tudo"; the Anúncios tab has its own editor, with no such button.

2026-12-31 (Claude): the fundo a file was made from is stored (`media.made_from`), and the pane has
"Ligado a" for files, fundos and slides. Lyrics have their own pane, which already had "Nova
versão" in "⋯"; the extra button added that day never showed and is gone.
At 960×510 there is no room for both: the actions show and "Ligado a" does not.

2026-12-31 (Claude): a picture or a video has "Exportar…" in its row menu; the copy is made on a
thread of its own. Still to do: the video's progress on its tile, the frame measure with something
on air, the restart-in-the-middle-of-an-export test, the look comparison.

2026-12-31 (Claude): the fundo's tile says how far its video is, and a test closes the app in the
middle of one: nothing reaches the library (only a finished file is imported).
