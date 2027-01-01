# 03 The pane

Status: claimed (Claude, 2026-12-31)
Blocked by: 02
Design: ../reference/library-new-all-pt-br-1080.png, ../reference/library-new-all-pt-br-680.png, ../reference/library-new-songs-pt-br-1080.png, ../reference/library-new-target-pt-br-1080.png, ../notes.md

## What

The right side belongs to the chosen item, of any kind. Replaces the song preview beside the list, the foot, and "Adicionando em…" in the header.

- `PANE_W` 400, or `PANE_SMALL_W` 264 when the page is under 1000 wide; `surface.panel`, `radius::LG`. From the top: the picture; the name and one line, with "Editar" (`EDIT_W` 88); the lyrics or nothing; the actions at the foot.
- The foot: "Mostrar agora" (`SHOW_W` 148), and the blue "Adicionar em <seção>" with ↵, joined to a caret (`TARGET_W` 32) that opens the sections. In the small pane, "Mostrar agora" is above it.
- An image or a video has "Usar como fundo" in place of "Mostrar agora". "Mostrar agora" for these and for slides is [15-ux/19](../../15-ux/tickets/19-show-now-for-everything.md); once that is built it goes in the item's menu.
- A song with versions has the version pills under its name, as the preview has today. The draft shows a song with one version.
- "Editar" opens today's page or sheet of that kind until tickets 08 to 10.
- Several chosen: "3 escolhidos", their names, and only "Adicionar em <seção>".
- With the run order locked, the blue button is dimmed and says why.

## Done when

- Tests: for each kind, which actions are there and what each one does; the section is kept for the next item; two versions; several chosen; locked.
- Choosing an item changes nothing on the output (a test with something on air).
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh library-new` draws the built view with the draft's fixture. Each PNG named above is opened beside its reference, and every difference is listed below, fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

- 2026-12-31: the panel (`view/library/pane.rs`) is beside the wall and the list of every kind but
  Anúncios, under the search and the kinds. It has the picture, name and line of the chosen item,
  "N escolhidos", today's song preview for Letras, and at its foot "Pôr no ar", "Adicionar em …"
  and the sections' caret. The page's foot and the header's "Adicionando em…" are gone there.
  Still to do: the lyrics as text lines, a song's preview on "Tudo", "Editar" for the other kinds,
  "Usar como fundo" for images and videos, the names of several chosen, and the fit and look checks.
- 2026-12-31: an image or a video has "Usar como fundo" in the panel, above "Pôr no ar". The design
  puts it in place of "Pôr no ar", but that only moves to the item's menu once 15-ux/19 is built, so
  both are there.
- 2026-12-31: beside the name, "Editar" (lyrics and slides) or "Renomear" (an image or a video,
  which has nothing else to edit until 08). Several chosen show their names under the count, as many
  as fit. Still to do: the lyrics as text lines, a song's preview on "Tudo", and the fit and look
  checks.
- 2026-12-31: on "Tudo" the panel shows the first two lines of a song or an announcement. The design
  shows them under the verse's name, and the whole preview is still only on Letras. The screenshot
  fixtures have no lyrics, so this was not seen drawn.
- 2026-12-31: `choosing_in_the_library_changes_nothing_on_the_output` covers a click, the arrows and
  typing on "Tudo" with a song on air.
- 2026-12-31: a song chosen alone on "Tudo" has the same preview as on "Letras" (versions, slides,
  "Editar", "•••"). The design draws the picture above the lyrics there; the preview has none.
- 2026-12-31: `every_kind_fits_the_small_windows_in_both_languages` covers the fit at 1280x680 and
  960x510, wall and list, in both languages (menus closed).

Look, 2026-12-31 (Claude): the built library at 1920x1080 (app on a virtual screen, sample data,
pt-BR) was compared with reference/library-new-all-pt-br-1080.png. Same parts in the same places.
Differences, left as they are:
- With nothing chosen the reference is not drawn. With a picture chosen (960x510) the actions
  stand one above the other; the reference puts "Mostrar agora" beside "Adicionar em …".
- The add button says "Adicionar no fim do roteiro", not the section's name, on a run order
  with no sections.

2027-01-01 (Claude): the song panel now has the picture of one slide (the one a search found, else
the first) and every slide's words under its name, in place of the grid of cards. Version pills
show only with more than one version. Seen in the running app at 1920x1080 and 960x510; at 960x510
there is no room for the picture. The "text too long" warning of the cards is no longer in the
library; the song editor still shows it.
