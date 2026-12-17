# 05 The tiles: the on-air rule, the outline and the video mark

Status: done
Blocked by: 01, 04
Design: ../reference/monitors-song-pt-br-1080.png, ../reference/monitors-black-pt-br-1080.png, ../reference/monitors-tile-selected-pt-br-1080.png, ../reference/monitors-video-pt-br-1080.png, the same at 680, ../notes.md#the-fundos-strip

## What

Draft: the tile loop in `strip` (`view/monitors_design.rs`). Real view: `view/backgrounds.rs`
(`paint_tile`, `tiles`), `app/mod.rs` (`apply_background_intents`).

- **Going on air through `view::on_air`** with the centre's switch (`!preview_mode`): switch off,
  a click selects and a double click puts it on air; switch on, a click puts it on air (and
  selects it); a double click on the tile already on air does nothing. Ctrl/Cmd-click and
  Shift-click still only change the selection. The tiles take no Enter. While a recording is open,
  a gesture that `on_air` turns into GoLive changes nothing (`recording::pointer_allowed`). Remove
  today's own double-click rule.
- **The outline and the name** (`radius::SM`, inside), first match:
  - its background is on the output and seen: `LIVE_STROKE` = 2 `emphasis`, name `emphasis`;
  - selected: 1 px `accent.base`;
  - chosen but the output is black or the background hidden (F3, F4): 1 px `border.control`, name
    "<name> · escondido" / "<name> · hidden" (new i18n key), `text.soft`;
  - otherwise 1 px `border.subtle`, name `text.soft`.
  The view needs to know black / background hidden: add it to `backgrounds::State`.
- **A video tile:** today's picture with a "▶" mark at the top left, `space::XS` in, on a
  `surface.scrim` chip `PILL_H` = 18 high and 1.2 × `PILL_H` wide, small `text.primary`. Remove
  the large play glyph. No poster frame (notes.md, Open).

## Done when

- Behaviour: gesture tests through `on_air` for the tiles (switch off and on, double click on the
  live tile, Ctrl/Shift-click, a recording open); tests for the outline table (seen, selected,
  hidden, rest).
- Fit: 1280×680 and 960×510, both languages: "<long name> · escondido" ellipsizes in the tile.
- Look: `scripts/view-screenshots.sh monitors-built`; the tiles in the four references above,
  1080 and 680, both languages. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation


Built in `view/backgrounds.rs` and `app/backgrounds_panel.rs`. A plain click or double click on a
tile is now `Intent::Press { key, double }`; the app's `press_background` runs it through
`view::on_air` with `!preview_mode`, `live` being the tile that is the background override, and
`recording::pointer_allowed`. Going on air also selects the tile. Ctrl/Cmd- and Shift-click stay
`Intent::Select`. Today's own double-click rule is gone.

`backgrounds::State` gained `hidden` (the live output's `Clear` has black or background) and
`selected` (the media selection when it belongs to this strip's tab). The outline is
`tile_look`, first match, inside, `radius::SM`. "<name> · escondido" / "<name> · hidden" is
`bg-tile-hidden`. A video tile gets the "▶" chip; the large play glyph and the "↻" loop mark go
(the references show neither). A video with no thumbnail yet (`Swatch::Film`) is painted as the
plain stand-in in the strip, since the black film card with its big triangle would repeat the chip.

Tests: `a_tile_goes_on_air_by_the_centres_rule` (switch off and on, double click on the live tile,
Ctrl/Shift-click, a recording open), `the_outline_follows_the_table_first_match`,
`a_long_hidden_name_ellipsizes_inside_its_tile` (1280×680 and 960×510, both languages), and the
view's press tests.

Look, `monitors-built` against `monitors-song`, `-black`, `-tile-selected` and `-video`, 1080 and
680, both languages: the outlines, the names, "· escondido" / "· hidden" and the chip match.
Differences:

- The reference's stand-in pictures vary in shade; the built ones are all `surface.control`
  (the fixture's `Swatch::Pending`).
- `hidden` is only false in the app test: no test drives a live output to black through the panel.
