# 05 Criar

Status: open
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
