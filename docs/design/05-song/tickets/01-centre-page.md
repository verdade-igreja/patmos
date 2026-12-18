# 01 A page in the centre column

Status: done
Blocked by: none (01-shell/06-bars is done)
Design: ../reference/song-page-pt-br-680.png, ../reference/song-new-en-1080.png, ../notes.md

## What

- `Centre.page` (in `view/shell.rs`) opens a page over the whole middle column: centre and the
  fundos strip, between the run order and the monitors, under the top bar and over the bottom
  bar. The run order and the monitors keep working.
- A page has a header (`HEADER_H` 48, line under it in `border.subtle`), a body and a foot
  (`FOOT_H` 52, line over it). "Voltar" and Esc close it ([Esc order](../../wireframes/flows.md)).
- The song detail, "Editar versão" and "Editar arranjo" stop opening as sheets; they become the
  song page (ticket 03). Settings, the library and Fundo animado stay sheets for now.

## Done when

- Tests: a page's rectangle is the middle column at 1280×680 and 1920×1080; the run order and
  monitors rectangles do not change when a page opens; Esc closes it.
- `scripts/check.sh` passes.

## Notes from implementation

- `view/page.rs`: `Page` (Song, Arrangement), `parts` (header 48, body, foot 52) and `frame`
  (ground, Voltar with CaretLeft, divider, title, the lines). `Regions.editor` is the middle
  column (centre ∪ fundos) while a page is open; the fundos strip is not drawn under it. The
  outer regions do not move (tests in `shell.rs`).
- The song editor ("Nova música", "Nova versão", "Editar versão") and "Editar arranjo" are no
  longer floating sheets: `Sheet::Song` and `Sheet::Arrangement` are gone, and the app keeps
  `page: Option<Page>`. Opening a page closes the floating panels (a sheet with a draft asks
  first). Their bodies are today's views inside the page; those keep their own buttons, so these
  two pages have no foot yet. The song page (ticket 03) replaces both bodies and brings the foot.
- The song detail stays the library's detail window until ticket 03: it lives on the library
  list, and moving it now would be redone there.
- Esc: menus and popups first, then a text field (the app remembers that one had the keyboard
  last frame, because egui drops the focus on Esc before the frame runs), then the floating
  panels, then the page. A song draft with changes asks before Voltar or Esc drop it. A page
  does not block the F-keys; it blocks the phone as `Editing`. A song draft kept across a
  restart opens the song page again.
- Look: `today-panels` states `song-editor`, `song-editor-new` and `arrangement` render as pages
  in the centre with the run order and Programa beside them.
