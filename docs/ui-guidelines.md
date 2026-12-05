# UI guidelines

How the Patmos operator interface is built and how it should look. Read this before you add or change
a screen. Every rule is here because we got it wrong once. The component catalog lives in
`crates/patmos/src/kit/`; this page says how to use it.

## 1. One widget per kind

If a kind of control exists in `kit/`, use it. Never build a second one in a view.

- **Close button:** one red "Fechar", top right of its sheet. Nothing else is red-and-close.
- **Red means close or delete.** `Tone::Close` is "Fechar". `Tone::Danger` is delete, remove and stop on air.
  Cancel and "keep editing" are neutral. Red must never mean "Cancel".
- **Confirmation:** one `confirm` modal for every "are you sure". Esc means no, Enter means yes, focus starts
  on the safe button, the confirm button is `Danger` for deletes. It covers the whole window with a backdrop;
  never draw a confirmation inside a panel body.
- **Menu and menu item:** `kit::Menu`. Never `ui.button` in a popup, never a stock `ComboBox`; use `select`.
- **Field:** `Field` (caption, control, reserved help or error line) with `TextInput` or `TextArea`.
  No hand-painted boxes, no raw `TextEdit` in a view.
- **Icons:** `kit::Icon` (Phosphor font). No Unicode arrows or `x` as icons.
- **Messages:** the fixed notice bar. No floating toasts: they would cover the monitors.

## 2. Tokens, never literals

Sizes, spacing, radii, text sizes, colours and shadows come from `kit/tokens.rs`, always through `Metrics`.

- Spacing scale: 2, 4, 6, 8, 12, 16, 24. Radius scale: 4, 6, 8, full. Three elevations: flat, raised, overlay.
- No `metrics.px(<number>)`, no `Color32::from_*` literal, no `egui::Shadow` outside the kit.
- Text uses a `TextRole` (caption, small, body, title, hero, key). Inter is the only text font.

## 3. Windows and sheets: big enough

Sheets, panels and dialogs that edit things (library, song, run order setup, announcements, settings) are
**large**. A tiny window for no reason is a bug.

- A work sheet covers most of the window: fill the window minus a margin (`kit::SHEET_MARGIN`, 48 px each side at
  scale 1), centred, shrinking with the window. It is never smaller than the old design size (the floor is
  that size shrunk to keep 24 px). Its rectangle is a function of the window only (`shell::work_sheet`).
  The topic panels (library, run setup, settings) and the sheets (song editor, announcements, text models,
  run-order template) all use it. The song detail window takes a column of the topic's area (about a third
  of the width), so the topic never overlaps it. Small confirmations and prompts stay compact (a few lines
  of text).
- The content must fit **without a scrollbar at the design size (1280x680) in both languages**, and at the smallest
  scale (0.75). Fix this by giving the sheet more room or by dividing the content into columns, not by
  adding a scroll area. A scroll area is only for content that is long by nature (a lyrics body, a long list).
- Use the width: put related fields side by side in columns instead of one narrow stack. Every work sheet has a
  fit test: draw it in the real sheet rectangle at 1280x680 and at 960x510 (scale 0.75), in both languages,
  and assert `kit::scroll_overflow` is zero. Scroll areas go through `kit::scroll_y`, which records the overflow.
- Do not set a sheet size from the content of one screenshot; size it from the window.

## 4. Stable layout (Still)

- A widget's rectangle never depends on its state: hover, focus, error, a longer label or the help line must not
  move or resize anything. Reserve space for help and error text. Only colours animate.
- Every control reports its rectangle to a test: the same rectangle in every state, and the label fits.

## 5. Interaction

- Every control draws a focus ring when focused, answers Tab, Space and Enter, and reports an accessibility label.
- Hover fades in about 90 ms; colours only.
- Tooltips go through `kit::tip`, also on dimmed controls.

## 6. Tests

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Each view keeps a fit test at 1280x680 and at the smallest scale, in both languages.
- The component gallery (`patmos --kit-gallery`) shows every component in every state, for manual visual review. There are no snapshot tests.
- A source test fails if a view uses a stock egui button, combo box, modal or text edit, or a literal size or colour.
  If you need an exception (a drawing that is not a control), add it to the allow-list with a reason.

## 7. Adding a component

1. Check the catalog: does something already do this? Extend it before you add a new one.
2. Put it in `kit/`, taking plain data and returning a response. It must not know the app.
3. Build it on the shared interaction path and the tokens. Add it to the gallery with every state.
4. Add the rectangle test. Then use it in the view.
