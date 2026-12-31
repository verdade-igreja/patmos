# UI guidelines

How the Patmos operator interface is built and how it should look. Read this before you add or change
a screen. Every rule is here because we got it wrong once. The component catalog lives in
the `patmos-kit` crate (`crates/patmos-kit/`); this page says how to use it.

## 1. One widget per kind

If a kind of control exists in `patmos-kit`, use it. Never build a second one in a view.

- **Buttons:** `Button` (label, `Variant`, `Size`, `Width`, optional key cap and icon) and `IconButton` (its `tip` is the
  accessibility label and the tooltip). The kit knows generic variants only: `Default` (solid blue; `.tone(..)` makes
  it green or yellow), `Secondary` (plain control), `Outline`, `Ghost` and `Destructive` (red). Sizes are `Sm`, `Md`
  and `Lg`. A chip, a toggle or a pick-one is a `Button` with `Size::Sm`, `.on(..)` or `Variant::Default`; a grid of
  pick-one buttons is `ChoiceGrid`. There are no other button wrappers.
- **Actions live in the app.** `app/view/purpose.rs` maps what a button does (`Purpose::Save`, `Add`, `Delete`,
  `Close`, `Plain`) to a variant with `.purpose(..)`, plus `close_button` ("Fechar", `CLOSE_W` wide). A view says what
  the button is for, never which colour. The kit names no app action.
- **Dimmed says why:** a button dimmed with `enabled(false)` takes `.why(..)` (one short line), which
  shows under the pointer and on keyboard focus.
- **Close button:** one red "Fechar", top right of its sheet. Nothing else is red-and-close.
- **Red means close or delete.** Only `Variant::Destructive` is red, and only `Purpose::Close` and `Purpose::Delete`
  (delete, remove, stop on air) map to it; a test enforces both. Cancel and "keep editing" are `Purpose::Plain`.
- **Confirmation:** one `confirm` modal for every "are you sure", and only for what cannot be undone (§8). Esc and a click on the backdrop mean no, Enter
  means yes (never on a danger dialog), focus starts on the safe button, the confirm button is `Danger` for deletes.
  A message with nothing to decline is an `alert`: one button, and a long body scrolls inside the card. It covers the whole window with a backdrop;
  never draw a confirmation inside a panel body.
- **Menu and menu item:** `kit::Menu`. Never `ui.button` in a popup, never a stock `ComboBox`; use `select`.
- **Field:** `Field` (caption, control, reserved help or error line) with `TextInput` or `TextArea`.
  No hand-painted boxes, no raw `TextEdit` in a view.
- **Icons:** `kit::Icon` (Phosphor font). No Unicode arrows or `x` as icons.
- **Messages:** one fixed notice card at the bottom of the right column, over the live rows and never over
  Programa. No floating toasts: they would cover the monitors. Say which kind: `notice.info(..)` leaves
  by itself, `notice.problem(..)` stays until closed (`app/notices.rs`).

## 2. Tokens, never literals

`crates/patmos-kit/src/tokens.rs` holds only the design scale and `apply_style`; `fonts.rs` the Inter and Phosphor fonts (`Fonts`, bytes under `crates/patmos-kit/src/assets/`). Colours live in `theme.rs`. Sizes go through `Metrics`.

The kit is the `patmos-kit` crate and depends on egui only, so it cannot name `patmos_core` or the app; `cargo test -p patmos-kit` runs without libmpv or any other workspace crate. `Metrics::new(scale)` takes a scale; the window-fit policy is the app's (`window_metrics` in `app/view/window_metrics.rs`): a window smaller than 1280×680 shrinks the UI, and no window draws it above scale 1. Slide fonts (Source Serif, Montserrat, `slide_font`) are output concerns in `slide_fonts.rs`; the app installs them with `operator::apply_style`.

- Spacing scale: `space` 2, 4, 6, 8, 12, 16, 24. Radius scale: `radius` 4, 6, 8, full. Control sizes: `size`
  (`CONTROL_SM` 24, `CONTROL` 32, `ROW` 40, `ICON` 16, `ICON_SM` 12, `CAPTION_H` 18, `HELP_H` 16). Two elevations:
  raised and overlay (`Elevation::frame` is the only place a shadow is built).
- Colours are slots of the `Theme` held in the egui context: `surface`, `text`, `border`, `accent`, `tones` (fill,
  hover, outline, text for Accent, Positive, Emphasis, Danger), `status` and a few singles. Read one with
  `ui.theme().surface.card` (a `Ui`, `Response` or `Painter`; from a context use `Theme::of(ctx)`). `Theme::patmos()` is
  the only place a hex is written; `apply_theme(ctx, theme)` swaps the palette and rebuilds the stock style. A
  function that takes colours but no `ui` takes a `&Theme`. Never call `ui.theme()` inside an egui lock closure
  (`fonts_mut`, `data_mut`, `input`): read it first. A view never writes a hex.
- `Tone` names a colour role (`Neutral`, `Accent`, `Positive`, `Emphasis`, `Danger`), never a screen or an action. A
  `Variant` is a tone plus an emphasis (`Solid`, `Outline`, `Ghost`), resolved from the `Theme` in one function.
- A size that belongs to one screen is a `const` at the top of that view module, written as a scale step or a
  named number. A size shared by several views lives in `app/view/mod.rs`; one that belongs to a widget lives in
  that widget's file in `crates/patmos-kit/src/`. None of them go back into `tokens.rs`.
- No `metrics.px(<number>)` in a view (a test fails on it), no `Color32::from_*` literal, no `egui::Shadow` outside
  the kit.
- Text uses a `TextRole` (caption, small, body, title, hero, key). Inter is the only text font.

## 3. Windows and sheets: three sizes

An opened window is one of three sizes (`Span` in `app/view/shell.rs`). The topic or sheet picks it
(`Topic::span`, `Sheet::span`). A new one does not compile until it chooses. Confirmations stay the
compact modal; they are not one of these sizes.

- **Small** (520×400 at scale 1): a few controls or a placeholder. Sound, the output monitor, diagnostics.
- **Medium** (840×600): a form that has notes or a short list. Updates and the phone remote. The content
  fills this width; a narrow column inside a larger window is the bug the updates page used to have.
- **Big**: the workspace. The window minus `SHEET_MARGIN` (48 px each side at scale 1), centred, and never
  smaller than the old wide design size shrunk to keep a 24 px margin. Libraries, the run setup, OBS, the
  announcements and text models.
- Small and medium stay their design size and only shrink, with the 24 px margin, when the window is
  smaller. Big is `shell::span_rect`. The song detail window is a sheet over the right of a big topic;
  the topic keeps its rectangle (the Still rule) and the detail covers part of it.
- The content must fit **without a scrollbar at the design size (1280x680) in both languages**, and at the smallest
  scale (0.75). Fix this by giving the sheet more room or by dividing the content into columns, not by
  adding a scroll area. A scroll area is only for content that is long by nature (a lyrics body, a long list).
- Use the width: put related fields side by side in columns instead of one narrow stack. Every work sheet has a
  fit test: draw it in the real sheet rectangle at 1280x680 and at 960x510 (scale 0.75), in both languages,
  and assert `patmos_kit::scroll_overflow` is zero (the app enables the kit's `scroll-probe` feature in its dev-dependencies). Scroll areas go through `patmos_kit::scroll_y`, which records the overflow.
- Do not set a sheet size from the content of one screenshot; size it from the window.

## 4. Stable layout (Still)

- A widget's rectangle never depends on its state: hover, focus, error, a longer label or the help line must not
  move or resize anything. Reserve space for help and error text. Only colours animate.
- A media thumbnail's width is the picture's aspect at the shared row height, and hover, focus, and selection do not change that rectangle.
- Every control reports its rectangle to a test: the same rectangle in every state, and the label fits.

## 5. Interaction

- Every control draws a focus ring when focused, answers Tab, Space and Enter, and reports an accessibility label.
  A text box is named by its `Field` caption, or else by its hint. A screen a view paints itself gives each
  clickable rectangle a `widget_info`; a test walks every design screen and fails on a control with no name.
- A list or grid of things (songs, slides, tiles) uses `patmos_kit::arrows`: ↑ and ↓ go from row to row and never to a
  button inside one, the row with the keyboard stays drawn, and an arrow never changes the output.
- Hover fades in about 90 ms; colours only.
- A tooltip comes from the control: an `IconButton`'s `tip` shows after the style's tooltip delay. Any other hover
  text goes through the kit's `TooltipExt::tooltip` (`.tooltip(text)` on a response), never `on_hover_text`.

## 6. Tests

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Each view keeps a fit test at 1280x680 and at the smallest scale, in both languages.
- The component gallery (`cargo run -p patmos-kit --example gallery --features shots [-- --lang en]`) shows every component in every state, for manual visual review. There are no snapshot tests. `scripts/gallery-screenshots.sh [folder]` saves one PNG per page, scale and language (default `target/gallery`) so the pages can be reviewed or compared without clicking through the window; the PNGs are not committed and not compared by any test.
- `scripts/view-screenshots.sh <screen|all> [folder] [--compare <reference-folder>]` saves one PNG per state, language and scale from the design harness (default `target/design/<screen>`). `all` runs each registered screen into `<folder>/<screen>` (default folder `target/design`). `--compare` prints the new PNG next to each reference PNG of the same name, or `missing: <name>`; it does not compare pixels, and no test compares these PNGs.
- A source test (`app_sources_use_the_kit_not_stock_widgets` in `crates/patmos/src/app/guards.rs`) fails if code under `app/` contains
  `egui::Button`, `ui.button(`, `selectable_label`, `ComboBox`, `egui::Modal`, `TextEdit::` or `on_hover_text`, or if a view passes a number
  literal to `px(..)`. A second test (`colours_are_read_from_the_theme_not_from_consts_or_literals`) fails if app code (in `guards.rs`) or kit code
  (in `crates/patmos-kit/src/tests.rs`) reads an old colour const or writes any `Color32::from_*` (app code takes translucent
  tints from the theme: `surface.scrim_soft`, `scrim`, `scrim_strong`, `caption_plate`, `accent.wash`; a colour stored in a document
  goes through `patmos_kit::color_from_rgba`). A third, in the kit, renders every gallery page under an
  inverted light theme and asserts the same rectangles (the Still rule under any palette). Test modules and `tests.rs` files are skipped. Keep it green; do not add exceptions.

## 7. Adding a component

1. Check the catalog: does something already do this? Extend it before you add a new one.
2. Put it in `crates/patmos-kit/`, taking plain data and returning a response. It must not know the app.
3. Build it on the shared interaction path and the tokens. Add it to the gallery with every state.
4. Add the rectangle test. Then use it in the view.

## 8. Calm look

Borrowed from the Mac apps volunteers already find easy (Keynote, Music, Finder). These rules apply on every
platform. None of them needs translucency or motion.

- **Weight and grey, not colour.** A screen uses at most four `TextRole`s. Importance comes from weight
  (`metrics.strong(..)`) and from `text.primary`, `soft` and `muted`, never from a tone. Colour is kept for meaning:
  amber is live, blue is the one action, red is close or delete.
- **Ticking numbers do not jitter.** A countdown, a clock or a slide count reserves the width of its widest form
  ("88:88", "88 / 88"), and its digits are right-aligned in that room. Inter's digits differ in width, and egui
  cannot switch on tabular figures.
- **Surfaces separate regions; borders frame pictures.** Neighbouring regions differ by `surface` tone
  (`bg`, `panel`, `card`). Do not separate them with a line. A 1 px border goes around a picture (a monitor, a
  thumbnail) or a field, and nowhere else.
- **A small choice opens next to what asked.** Picking a section, a model or a target opens a `kit::Menu`
  anchored to the control that was clicked. It does not open a sheet, and it does not ask again for something
  already chosen.
- **Undo instead of "are you sure".** An action that can be reversed (remove from the run order, delete a slide,
  clear a background) happens at once. The notice card then offers "Desfazer" for a few seconds and Ctrl+Z (Cmd+Z)
  does the same. The `confirm` modal is only for what cannot be undone: deleting a song from the library, or
  wiping settings.
- **One icon family.** Phosphor Regular through `kit::Icon`, at `size::ICON` or `ICON_SM`. Each icon has a label
  next to it or a `tip`. No emoji, no glyphs from another font, no filled or bold variants mixed in.
- **Corners and gaps repeat.** A corner's radius comes from the kit widget it belongs to. A shape a view paints
  itself takes the radius of the nearest kit widget (a tile like a card, a tag like a pill). Gaps come only from
  `space`, so the same gap reads the same on every screen.
