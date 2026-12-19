# 02 Fundo animado in the Fundos strip

Status: done (2026-12-19)
Design: owner, 2026-12-18: "the fundo animado plugin should appear on the bottom section of
Fundos with the predefined recipes and a button to create a new one or to modify an existing
one, so the person can edit it, change and save as new or save the current one."

## What

- The Fundos strip (`app/view/backgrounds.rs`, app side `app/backgrounds_panel.rs`) gets a third
  kind: **Imagens · Vídeos · Animados** (en: Images · Videos · Animated) in the same kit
  `segmented`. The playlist button is hidden on Animados (its slot stays, empty, so the header
  does not move: still rule).
- Animados lists the looks of the backdrop book (`backdrop.rs`: stock recipes and saved ones), one
  16:9 tile each with its cached still (`Stills`, as `view/fundo.rs` does), name under it, same
  tile size as images. The look on the projector gets the live outline (as `fundo.rs`).
- The first tile is **Novo fundo** : a dashed 16:9 slot with a Plus icon and "Novo fundo"
  (en "New background"). It opens the editor on the default recipe (`new_background`).
- Click on a look: the same on-air rule as other tiles (`Intent::Press`): with "Publicar com um
  clique" on it goes live (`put_live`), otherwise it selects. Turning it off: the tile menu's
  "Tirar fundo" / F4 as today for the generated layer (`set_on(false)`).
- Tile menu (right click / …): **Usar como fundo**, **Editar…**, **Favorito**, separator,
  **Apagar** (kit `Confirm`, disabled on the live look), reusing `fundo.rs` actions.
- **Editar…** and Novo fundo open the existing full editor (`fundo.rs` edit view, ticket
  11-plugins/08) as a kit `Sheet`/modal over the main screen, not by sending the user to
  Configurações. Its bottom row becomes: Ghost **Exportar vídeo…** left; right: Secondary
  **Salvar como novo** (always: adds a new book entry with the typed name, or "<nome> 2"),
  Secondary **Salvar** (overwrites the opened look; hidden for Novo fundo and for stock looks,
  which are read-only), blue **Usar agora**. Add `Book::save_as_new` and `Book::overwrite(id)` in
  `crates/patmos-backdrop/src/book.rs` with tests. Esc / close keeps nothing unsaved.
- The Configurações > Fundo animado page stays for now (it shares the same code).
- i18n keys in both catalogs.

## Done when

- Tests: the Animados tab lists the book's looks plus the Novo tile; a press on a look follows the
  on-air rule; Salvar overwrites only that entry; Salvar como novo adds one; stock looks cannot be
  overwritten; a tile's rect does not depend on live/selected; the header rects are the same on
  the three tabs.
- Fit: 1280×680 and 960×510, both languages (the existing header fit test covers three labels).
- Look: screenshots of the strip on Animados and of the editor sheet; describe them under Notes.
- `scripts/check.sh` passes.

## Notes from implementation

## Notes (done)

- Fundos has a third tab, Animados: a "Novo fundo" tile, then the stock looks and saved
  fundos, with the same click (preview) and double-click (live) as the file tiles.
- "Novo fundo" and a look's menu open the Fundo animado sheet. Salvar overwrites the open
  fundo (only shown when there is one to overwrite), Salvar como novo keeps both.
- Screenshots checked: today-panels fundos-animados and fundo-sheet, pt-BR and en.
