# 05 Criar

Status: claimed (Claude, 2026-12-31)
Blocked by: 03
Design: ../reference/library-new-create-pt-br-1080.png, ../reference/library-new-nothing-pt-br-1080.png, ../notes.md

## What

Replaces the dashed "+ Nova música", "+ Novo deck…" and "+ Novo anúncio" rows, "Importar…" and "Novo fundo".

- "Criar" is always beside the search. Its menu (`CREATE_MENU_W` 312, entries `MENU_ITEM_H` 48 with an icon and a line under the name): Letra, Fundo animado, Slides, Anúncio, Trazer do computador…. The kit's menu entry needs the second line.
- Each one opens the page or sheet that makes it today, and goes to the new item on the wall when it is done.
- "Trazer do computador…" is one file dialog for images, videos and lyrics. Patmos sees what each file is. A folder of lyrics is accepted too. Files dropped on the page do the same.
- Nothing found: "Nada com “maré”", with "Criar a letra “maré”" and "Criar o fundo “maré”".

## Done when

- Tests: each entry; one drop with an image, a video and a lyrics file; a file Patmos cannot read is named in the notice; the text searched is the new item's name; Esc closes only the menu.
- Everything the old rows did can be done from here, listed below one by one.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

- 2026-12-31: "Criar" stands beside the search on every kind, and the dashed "new" rows and
  "Importar…" are gone from Tudo, Letras, Imagens, Vídeos and Slides. Where each old place went:
  "+ Nova música" is "Letra"; "+ Novo deck de imagens…" and "+ … de uma pasta…" are the two
  "Slides…" entries; "Importar…" is "Trazer imagens e vídeos…"; "Importar pasta…" is "Importar pasta
  de letras…" and stays in the "•••" of Músicas; "Aparência da letra…" moved to that "•••".
- Differs from the design: there is no "Fundo animado" (04), bringing images and lyrics is two entries, not one dialog, and
  Anúncios keeps its "+ Novo anúncio" row until its own page changes.
- To do: one dialog for every file, going to the new item, the
  "nothing found" offers for a background, and the fit and look checks.
- 2026-12-31: each entry has an icon and a line under its name (`MenuBody::detail_item`, shown in the
  gallery's menus). The open menu was not seen drawn or compared with `library-new-create`.
- 2026-12-31: "Trazer do computador…" is one dialog for images, videos, PDFs and lyrics files. A
  folder of lyrics keeps its own entry, since a file dialog cannot pick files and folders at once.
  A file Patmos cannot read is told by its type (".xyz"), not by its name. Media brought this way
  still joins the run order, as before.
- 2026-12-31, look at the open menu (1080 and 510, pt-BR) beside `library-new-create`: names are
  bold now. Left different, on purpose: six entries, not five (two for slides, one for a lyrics
  folder, no "Fundo animado" until 04), and some of the lines under the names are worded otherwise.
  No entry is lit when it opens. The menu fits at 510.
- 2026-12-31: images and videos brought from the library page are chosen there and scrolled to
  (they still join the roteiro), and so are new slides. A new announcement does not do this yet.
- 2026-12-31: `every_kind_fits_the_small_windows_in_both_languages` covers the fit at 1280x680 and
  960x510, wall and list, in both languages (menus closed).
- 2026-12-31: a new announcement is scrolled to on Anúncios, where it is chosen for editing, and a
  search that would hide it is cleared.
- 2026-12-31: "Criar" has "Fundo animado" (second entry, seven in all). It opens the same editor as
  "Novo fundo" in the strip, and a look saved there is chosen on "Tudo" when the editor closes.
- 2026-12-31: with nothing found on "Tudo" the page says "Nada com “…”" and offers the lyrics and,
  under it, the fundo animado with the typed name.

2027-01-01 (Claude): the Anúncios tab has "Cópia" in its "⋯", above "Apagar"; the copy is the one
then being edited.
