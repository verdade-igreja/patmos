# 02 Biblioteca: calm polish (Mac-like)

Status: done (2026-12-19)
Blocked by: 01
Design: ../../wireframes/reference/wire-library-songs-pt-br-680.png,
../../wireframes/reference/wire-library-media-pt-br-680.png, ../reference/library-*-pt-br-1080.png
(today's built look: the "before"), docs/ui-guidelines.md §8 "Calm look"

The owner says the built library looks cramped and ugly and is hard to use. It should feel like a
calm Mac app (Music, Finder) and stay close to the wireframe. Change looks and layout only.
Behaviour, intents and the data the view gets stay as they are.

## What

In `crates/patmos/src/app/view/library.rs` and `view/song_detail.rs`:

1. **Tabs are a tab bar, not three boxes.** Músicas · Slides · Mídia are plain text labels in a row
   (TextRole for a heading, strong when chosen) with a 2 px accent underline under the chosen one
   and a 1 px soft rule under the whole bar across the page width, as in the wireframe. Every
   label keeps a fixed rectangle (Still rule: only colours change with the choice).
2. **Rows breathe.** Song/slide list rows: the title in the body text role (not small), the
   subtitle in small/soft, and the row height grows to fit both with `space::SM` above and below.
   The chosen row is NOT a solid bright-blue fill: use the kit's soft selected fill (a card tone)
   with a 1 px accent outline and a rounded corner, as drawn in the wireframe. Hover is a faint fill.
3. **"No roteiro" is a small pill** (the kit pill/tag look), not loose text.
4. **One create action.** Keep the dashed "+ Nova música" under the list. "Importar pasta…" leaves
   the list: it goes into the header's "•••" menu of the Músicas tab (add an entry if needed, same
   intent as today).
5. **Song preview is a grid of small cards.** The slide previews under the song are 16:9 cards,
   2 across, each at most 260 logical px wide (they do not stretch to fill 1920 px). The caption
   "1 · Verso" sits above each card. The arrangement line uses the short section names the data
   already has (V1 C V2), as chips in the pill look, not "Seção 1 · Seção 2" if a short form exists;
   if the data only has long names, keep them but render them as pills.
6. **Version switch** (Original / Acústica / Tradução) is a pill row like the wireframe: rounded
   pills sized to their label, the chosen one with the accent outline and soft fill. Not wide
   rectangles.
7. **Media filter** (Tudo / Imagens / Vídeos) is ONE joined segmented control (`patmos_kit::segmented`)
   sized to its labels, not three boxes. The search field is shorter (about half the width) so
   the row reads: search · filter · (space) · Importar…
8. **Collections** (Toda a mídia · 8, Culto · 4, …) use the same pill look at the body text size.
9. **Media tiles show a picture in the design fixture.** In `crates/patmos/src/app/design/` the
   library-media fixture paints tiles with no texture, so they are flat grey and look broken. Give
   each fixture tile a simple generated texture (a two-colour gradient, a different hue per file)
   so the screenshot shows pictures. The real app path is unchanged.
10. **Fewer outlines.** Remove borders around things that are not a field or a picture (§8:
    surfaces separate regions; borders frame pictures and fields only).

Use only `patmos_kit` widgets and tokens (`space::*`, `radius::*`, `TextRole`, metrics). No stock egui
widgets, no literal colours, no `px(<literal>)` in view files (constants are fine), see the guards
test in `crates/patmos/src/app/guards.rs`.

## Done when

- `cargo build -p patmos --all-features` is clean with no warnings, and
  `cargo clippy -p patmos --all-targets --all-features -- -D warnings` passes.
- The view tests in `library.rs` still hold their meaning (controls inside the page in both
  languages, rects do not move with the choice, clicks become intents). Update rect expectations
  if the layout changed.
- Screenshots: `scripts/view-screenshots.sh today-panels <folder>` and the library-* PNGs compared
  with the wireframes; copy the new `library-*-{pt-br,en}-1080.png` into `../reference/`.
- `## Notes from implementation` below lists what changed and any difference from the wireframe.

## Notes from implementation

Look only, in `view/library.rs`, `view/song_detail.rs` and the `today-panels` fixture.
Intents are unchanged. `cargo build -p patmos --all-features` and
`cargo clippy -p patmos --all-targets --all-features -- -D warnings` are clean.
The view tests were updated for the new header menu and were not run here
(`cargo test` and `scripts/check.sh` belong to another session). Status stays open
until those pass.

- Tabs are text (Title, strong when chosen), a 2 px accent underline, and a 1 px
  soft rule across the page. Each label's rectangle is measured on the strong face.
- Song and slide rows: body title, small soft subtitle, `space::SM` above and below.
  The chosen row is `accent.bg` with a 1 px accent outline and a rounded corner.
  Hover is a faint fill. "No roteiro" is a small pill.
- "+ Nova música" stays dashed under the list. "Importar pasta…" moved into a "•••"
  on the Músicas header, same `Intent::ImportFolder`.
- Song slides are 16:9, two across, each at most 260 px, caption above the card.
  The arrangement string is split on " · " and drawn as pills. The fixture passes
  `V1 · C · V2 · C · B · C`. A song whose data only has long names keeps them, as pills.
- The version switch is a pill row sized to the labels (strong face, so choosing one
  does not move the others). The chosen pill has the accent outline and the soft fill.
- The media filter is one `patmos_kit::segmented`, as wide as its labels. The search
  is about half the row: search, filter, space, Importar….
- Collections use the same pill look at body size.
- Fixture media tiles are a two-colour gradient from theme colours, a different pair
  per file. A real file with no texture is still Film or Pending.
- Borders stay on fields, pictures, the chosen accent outline, and the dashed create
  rows. An unchosen pill has a fill and no border.

Compared with `wire-library-songs` and `wire-library-media`. Differences, kept:

- No Anúncios tab (part 09; already true).
- The media grid is 5 across at 1920. The wireframe's 3 across is the 1280 frame.
- The search stays "Buscar música ou artista" (it does not read lyrics).
- The filter is the kit segmented control, so each segment keeps its own corner.
  One outer capsule would be a kit change, which this ticket does not allow.
- Unchosen pills have no hairline. The wireframe draws one on every chip. §8 keeps
  a border for a field, a picture, or the chosen accent outline.
- The page chrome is the live app, not the wireframe's top bar.
- "+ Nova música" stays dashed. Import is the Músicas header "•••", left of
  "Adicionando em…", not a second dashed row. The wireframe's numbered "•••" sits
  on the run-order title.
- The version row shows every version, sized to the label.
- The fixture arrangement is the short labels, and its slide captions are
  "1 · Verso" / "2 · Refrão" (en: Verse / Chorus). A live song still gets one
  string, joined from the long section name (`section.name`, or "Seção {n}").
  The short label (`V1`, `C`) is not in that string, and this ticket does not
  change what the view is given, so those pills stay the long names.
- A version pill or a collection pill that would pass the right edge is left out.
  The screenshots fit. A longer row does not scroll.
- Fixture videos are a gradient plus the duration pill. A real video with no frame
  is still the black film mark. Slides decks in the fixture still have no picture.

Closed 2026-12-19: `scripts/check.sh` passes on main (883 tests). The today-panels songs-detail,
slides and media screenshots were compared with the wireframes again and copied into
`../reference/`. The "No roteiro" text pill on song rows has since become the roteiro icon
(ticket 12/12).
