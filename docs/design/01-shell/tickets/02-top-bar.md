# 02 Top bar

Status: done
Blocked by: 01
Design: ../reference/shell-live-pt-br-1080.png, ../reference/shell-live-en-680.png, ../notes.md#top-bar

## What

The top bar's new layout in `crates/patmos/src/app/view/top_bar.rs`, in `Regions::top`.

- Brand "Patmos", strong `TextRole::Body`, in an 88 wide slot (`BRAND_W`).
- The seven root menus as ghost `Button`s, `Size::Sm`, `Width::Fit`. Under a **1600** wide
  window (`MENUS_FOLD_W`, design points), one ghost "Menu" `Button` with `Icon::List`,
  `Size::Sm`, opens a menu whose entries are the seven roots. Each opens its submenu as
  today. The menu entries and their intents do not change.
- After a `space::XXL` gap, the on-air status: an amber pill (`theme.emphasis`, text
  `surface.bg`, strong `TextRole::Small`, `space::SM` padding, `radius::SM`) with "AO VIVO" /
  "LIVE", then the open item and its position (`"{title}  {n} / {count}"`) in strong body
  text in `theme.emphasis`, truncated to the room left. Nothing when nothing is live. Reuse
  `on_air_text` for the words.
- Right-aligned, the seven shortcuts as `patmos_kit::shortcut_button`, 112 wide
  (`SHORTCUT_W`), `space::XS` apart, in the order F1, F2, F3, F4, F5, F6, A. Auto is `strong`.
  Their labels, `on`, `enabled` and `warm` come from today's state (`enables`, `tick_on`), as
  now.
- Replaces `layout_widths`, `status_room` and the current status placement. Delete what is
  left unused.
- The draft: `top_bar_design` and `on_air` in `shell_design.rs`.

## Done when

- Behaviour: a test that the menus fold under 1600 and not at 1600. A test that the keys'
  rectangles are the same with Auto on and off, and with nothing live (Still rule).
- Fit: at 1280×680 in English, the status and the keys do not overlap, and the longest
  fixture title truncates.
- Look: the top bar in the four reference PNGs matches. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

The bar follows `top_bar_design` / `on_air` in `shell_design.rs`. "Patmos" is strong body text in an 88-wide slot. Under a window whose width in design points is below 1600 the seven roots fold into one ghost Menu button (`Icon::List`, `Size::Sm`); at 1600 and above they stay seven ghost buttons. The on-air line is the amber pill plus `"{title}  {n} / {count}"` (0-based index, two spaces), and it is empty when nothing is live. The seven keys are right-aligned, 112 wide, `XS` apart, Auto `strong`. `layout_widths`, `status_room` and the logo are gone. Settings dots are not painted; `root_dots` stays for the tests. Horizontal padding is `space::LG`. The 1 px `border.subtle` line sits on the bottom edge.

`on_air_text` now returns the pill and the item, or `None`. The live index comes from the song or deck playback (`PatmosApp::live_place`), not from the centre's preview choice.

Look. `scripts/view-screenshots.sh main` wrote `target/design/main` (1280×680 and 960×510). The top bar of `main-live-en-1.png` and `main-live-pt-br-1.png` was compared with `shell-live-en-680.png` and `shell-live-pt-br-680.png`. The 1080 references were opened for the unfolded roots; `main` has no 1920 frame, and the fold is covered by tests (`menus_fold_under_1600_and_not_at_1600`, `the_roots_stay_unfolded_from_1600_up`). The rest of the `main` frame (event header, right column, fundos) is still today's and belongs to tickets 03–05.

Top-bar differences, all from keeping today's shortcut strings (the ticket says not to change them; the draft hardcodes the shorter words):

- English F1 is "Reset". The reference is "Restart".
- English F3 is "Hide all". The reference is "Black". Portuguese F3 is "Esconder tudo". The reference is "Preto".
- English F4 is "Hide background". The reference is "Clear bg". It fits in the 112-wide key.
- English F6 is "Stop announcements", which ellipsizes to "Stop announcem…" in the 112-wide key. The reference is "Clear notices". Portuguese F6 "Tirar anúncios" fits, and matches the reference.
- Portuguese F1, F2, F4, F5 and Auto match the reference (Reiniciar, Esconder texto, Tirar fundo, Congelar, Auto). English F2 "Hide text", F5 "Freeze" and Auto match.

What matches: the word Patmos, the folded Menu button with the list icon at 1280, the amber LIVE / AO VIVO pill, and the live line "Great is the Lord  2 / 3" / "Grande é o Senhor  2 / 3". Nothing is drawn there on `nothing-open`. The unfolded roots at 1600 and above are Run order, Songs, Slides, Media, Announcements, Settings, View (and the Portuguese names), the same as the 1080 references. No settings dots, matching the references.

Fit. At 1280×680 in English the status rect ends before the first key. The longest fixture title, "How great is our God  2 / 3", fits in that room and is not ellipsized. A longer title is ellipsized inside the status rect and still does not meet the keys.

Review fix. egui keeps one open popup per viewport, so opening a submenu from the folded Menu closed the Menu list. The list now keeps its own open flag (`fold_is_open`), and egui's popup memory belongs to the submenu alone. `a_folded_submenu_opens_beside_the_roots_and_an_entry_closes_both` covers it. A song on a detour shows its title without `n / count`, because a detour has no place in the arrangement.
