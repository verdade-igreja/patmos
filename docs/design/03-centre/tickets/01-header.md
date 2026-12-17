# 01 The header and the centre-built screen

Status: done
Blocked by: none
Design: ../reference/centre-nothing-pt-br-1080.png, ../reference/centre-song-hint-pt-br-1080.png, ../reference/centre-song-single-hint-pt-br-1080.png (the header row only), ../notes.md#the-header

## What

- **The look check's screen, first:** add the design screen `centre-built`
  (`crates/patmos/src/app/design/centre_built.rs`, registered in `design/mod.rs`) that draws
  today's window as `centre` does and the real centre view in the centre rect, with the same
  states, frame and fixture as `design/centre.rs`. Share the fixture rather than copy it (move
  the slides, deck, video, image and announcement data into a function both screens call). Its
  PNGs then compare one-to-one with `docs/design/03-centre/reference/`, for this ticket and
  the next five.
- **One header for every kind**, at the top of the centre rect, `HEADER_H` = 46, as `header` in
  `crates/patmos/src/app/view/centre_design.rs`: the kind tile (`TILE` = 22, `kind_icon`), the
  title (strong `TextRole::Title`, ellipsized), and from the right `space::LG` in: "⋯"
  (`IconButton`, `Icon::Dots`, `Variant::Ghost`, `.on` while its menu is open, dimmed with
  nothing open), `space::SM`, the hint icon (`Icon::Info`, ghost, `.on` while open),
  `space::XS`, the kit `Switch` (`CLICK_W` = 180). A 1 px `border.subtle` line under it.
- **The switch:** label i18n `centre-one-click` ("Publicar com um clique" / "Publish on one
  click"). `on` is `!preview_mode`. A toggle flips `preview_mode` through today's
  `toggle_preview` (so it is stored as today). Keep the old `Intent::Quick` path working until
  ticket 03 removes the old bar, or remove it here if nothing else needs it.
- **The hint bubble:** `hint_bubble` in the draft. Text i18n `centre-hint-double` / `centre-hint-single`
  (the two sentences in notes.md). Open state kept in egui memory; a click outside closes it.
- **"⋯":** opens the selected row's menu, built with `run_order::entries` exactly as the row's
  "⋯" does (same entries, same actions). Its new settings come in ticket 06.
- **Nothing open:** empty tile outline (1 px `border.subtle`), "Nada aberto" / "Nothing open" in
  `text.muted`, and "Clique em um item do roteiro para abri-lo aqui." centred in the body.
- **Remove:** the centre split's hint band and `paint_click_mode` (`centre/mod.rs`), the
  placeholders with nothing open, `top_bar::click_mode_text` and its i18n keys if unused. The
  song's title row inside the graph stays until ticket 03.
- The body below the header keeps today's content for now; later tickets replace it.

## Done when

- Behaviour: a test that the switch's toggle flips `preview_mode` and that `on == !preview_mode`;
  a test that the header's "⋯" and the row's "⋯" give the same entries for each kind; a test
  that "⋯" is disabled with nothing open.
- Fit: at 1280×680 and 960×510, in both languages, a long title ellipsizes before the switch and
  nothing overlaps.
- Look: `scripts/view-screenshots.sh centre-built`; the header rows of the three references
  above match. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

Compared `scripts/view-screenshots.sh centre-built` with the three header references (pt-BR, 1080). The header band itself (kind tile, title, switch, hint icon, "⋯", and the line under it) matches those references.

- Nothing open: empty tile, "Nada aberto", switch off, "⋯" dimmed, and "Clique em um item do roteiro para abri-lo aqui." centred in the body.
- Song with the hint: music tile, "Manhã no monte", switch off, info icon lit, bubble "Dois cliques põem no ar. Com o teclado: o primeiro Enter seleciona, o segundo põe no ar."
- Song, single click, hint: the same header with the switch on and the bubble "Um clique ou Enter põe no ar."
- The body under the header is still today's content. Song states show today's slide list, the Normal/Rápido bar and the preview, not the new slide grid. Deck, video, image and announcement show today's viewer.
- `deck-menu` opens the selected row's real menu from the header "⋯" (Subir, Descer, Remover for this fixture), right-aligned so it stays in the centre. The design menu (Encaixe do arquivo, Tempo por imagem, Repetir no fim, …) is ticket 06.
- With a song on air, today's program monitor draws an "AO VIVO" badge beside the long hint bubble. The reference monitor is empty, so that badge is not in the reference.
- A recording or a page still replaces the whole centre, so those states have no header. The song title row inside the graph stays until ticket 03.
- The hint bubble is a foreground area that takes its own clicks, so a press on the text does not reach the slide list or the viewer; a click outside still closes it and still reaches that target.
- The header's kind and title come from the item the centre has open. A library song shows its music tile and title, with "⋯" dimmed; a selected row that is not the open item does not change the header. "⋯" is enabled only when the open item is a run-order row.
- While a run-order confirm is up, the header's "⋯", hint and switch are disabled with the same `confirm.is_none()` check the column uses.

