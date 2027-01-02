# 04 Fundos animados on the wall

Status: claimed (Claude, 2026-12-31)
Blocked by: 03
Design: ../reference/library-new-fundo-pt-br-1080.png, ../notes.md

## What

- The saved fundos animados are items like the others. The tile is a still (`patmos_backdrop::Stills`), made on a worker and kept. The pane plays the chosen one, and only that one: read [docs/speed.md](../../../speed.md) first.
- The one action is "Usar como fundo" (↵): the same as a click on it in the Fundos strip. The one on the wall is marked "No ar" in amber.
- "⋯" has Renomear, Duplicar, Favorito and Excluir, with undo. Deleting one a song uses follows 15-ux/87.
- The strip and the library read the same list: a change in one is seen in the other at once.

## Done when

- Tests: use, rename, duplicate, favourite, delete and undo, each seen in the strip; the GPU missing shows a plain tile and no error on each frame.
- With a video on air at 1080p, opening the library on "Fundos animados" drops no frame, measured as docs/speed.md says and written here.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation
- 2026-12-31, first part: the kept fundos animados (made, favourite or on the wall) are on "Tudo"
  with their still, painted on a worker, and in the panel. ↵ and "Usar como fundo" do what a click in
  the strip does. They never go into the run order. Still to do: the "Fundos animados" kind, the
  playing picture in the panel, the words of the "No ar" mark (today an amber dot), "⋯" with undo, the frame measure
  with a video on air, the fit and look checks. Seen in the running app on a virtual screen (tile, dot, panel).

2026-12-31 (Claude): the right-click menu of a fundo animado on "Tudo" now has
Favoritar / Tirar dos favoritos and Excluir (with the strip's question; not for the
one on the wall). Menu seen in the running app; the question is covered by a test.
Still open: Renomear, Duplicar, undo for Excluir.

2026-12-31 (Claude): Renomear is in the right-click menu for saved (not ready-made) fundos.
Duplicar needs a decision: the look book holds one entry per picture, so an exact copy is not
kept. Options: drop Duplicar (change the copy in the editor and "Salvar como novo"), or make
Duplicar open the editor on a copy. Still open: Duplicar, undo for Excluir.

2026-12-31 (Claude): the "Fundos animados" tab is in, between Vídeos and Slides. It is "Tudo"
left with the fundos only, so choosing, the panel and the menu are the same.

2026-12-31 (Claude): after Excluir (from the Library or the strip) "Desfazer" puts the fundo back
where it stood, on the songs and roteiro items that wore it too.

2026-12-31 (Claude): the panel plays the chosen fundo animado, and only that one, at about 30
pictures a second. The frame measure with a video on air is still to do.

2026-12-31 (Claude): the tile of the fundo on the wall says "No ar" (amber border) in place of the
dot. Seen in the running app at 960x510. Duplicar: "Variação" does it.

2027-01-01 (Claude): a favourite chosen in the library is covered in the strip's list (`a_favourite_chosen_in_the_library_is_the_strip_s_favourite_too`).
