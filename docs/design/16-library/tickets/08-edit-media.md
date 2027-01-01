# 08 Work on an image, a video, slides, an announcement

Status: open
Blocked by: 03
Design: ../reference/library-new-edit-image-pt-br-1080.png, ../reference/library-new-edit-image-pt-br-680.png, ../notes.md

## What

"Editar" keeps the page: the header has "← Biblioteca" and the item's name, the wall becomes the preview, and the pane its tools. It saves by itself and says "Salvo".

- Image and video: Nome, Encaixe na tela, Coleções. Encaixe has the four of today (Preencher, Ajustar, Esticar, Original); the draft shows three. This does the renaming of [15-ux/54](../../15-ux/tickets/54-rename-and-delete-in-library.md); renaming and deleting a collection stay there.
- Slides: the pictures under the preview, dragged into order, with add and remove; name; how each picture fits. The seconds and the repeat belong to the item in the run order, and stay there.
- Announcement: today's fields (name, text, place, movement, time). Changing one that is on air does what it does today.
- Esc goes back to the wall at the same scroll and choice. Each change is one step of Ctrl/Cmd+Z.

## Done when

- Tests: each field saves and is seen on the wall, in the strip and in the run order; undo; Esc keeps the place; an announcement on air behaves as before.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

2026-12-31 (Claude), first part: "Editar" on a picture or a video opens the page: preview, Nome,
Encaixe na tela (four), Coleções, "Slides"/"Letra", "Usar como fundo", "Adicionar ao roteiro";
each change is one step of Ctrl/Cmd+Z. Differences from the reference: no "Salvo" word, no
"+ Nova" collection, the add button does not name the section. Still to do: slides, announcements.

2026-12-31 (Claude), slides: "Editar" opens a page with the preview, the pictures under it (click
chooses, drag moves), Nome, "Antes"/"Depois"/"Tirar", "+ Imagem" (from disk), and the fit of the
chosen picture. Each change is one undo step. A deck held by a locked run order keeps its order.
While what is edited is on the projector, the caption says so instead. Not done: dropping files on
the page, adding pictures already in the library. Still to do: announcements.

2026-12-31 (Claude), announcements: their fields are the Anúncios tab itself; "Editar" on one in
"Tudo" goes there with it chosen. Left as it is (no separate page). Esc does not return to "Tudo".

Fit, 2026-12-31: the picture and slides pages were seen at 960x510 in pt-BR and en; nothing is cut.
Not seen at 1280x680, and no comparison with the reference PNGs of this ticket by the view script.

2026-12-31 (Claude): the picture and video page has "Salvo" (not while a typed name is still in
the box), "+ Nova" (asks for the name; the collection starts with this file, one undo step), and
its add button says where it adds. The slides page has "Salvo" too. Compared at 960x510 in pt-BR
with library-new-edit-image-pt-br-680.png: the one difference left is the fourth "Encaixe"
(Original), which the program has and the draft left out.
Still to do: on the slides page, dropping files and adding pictures already in the library.

2026-12-31 (Claude): files dropped on the slides page join the end of the slides (covered by a
test of the drop; not tried with a real drag). Still to do: adding pictures already in the library.

2026-12-31 (Claude): "Da biblioteca" on the slides page shows the library's pictures; a click
adds one to the end, and "Voltar" or Esc returns to the slides. Seen in the running app at 960x510.
The slides page's add button showed the id `edit-file-add` (removed wording, 01e1854), and a folded
section's "+" tooltip showed `run-section-add`; both fixed, and a test now fails for any id the
code asks for that the catalogs lack.
