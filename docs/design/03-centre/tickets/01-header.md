# 01 The header and the centre-built screen

Status: open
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

