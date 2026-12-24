# 09 Generated stills: backgrounds made from recipes

Status: done. Asked by Gustavo on 2026-12-24.
Blocked by: 05, 06
Suggested model: Opus
Design: ../reference/fundos-a-gerados-*.png and fundos-b-gerados-*.png (made by 01), ../notes.md.
Until Gustavo picks a or b, match the Gerados tab both share.

## What

The app ships a few still backgrounds of its own, as recipes in the code and not as image files.
The model is the sample tiles of the design screens: plain colours and soft dark gradients.

- A recipe: id, name in pt-BR and en, top colour, bottom colour (equal for a plain colour), how dark
  the edges are. About 12 of them, both kinds, all readable behind white lyrics.
- One pure function paints a recipe at 1920×1080 on the CPU, with a little dither so a dark gradient
  does not band. The same recipe always gives the same bytes.
- The library paints each recipe once into its media folder and records which recipe made the file.
  A new recipe in a later version is added once. A deleted one stays deleted. Never on the UI thread.
- The Fundos panel gets a fourth tab, "Gerados" / "Generated", after "Animados". These files are
  listed there and not under "Imagens".
- Otherwise a generated still is an ordinary image: background, defaults, run order, remote, menus,
  search by name and by colour (08 works from the picture, so nothing more is needed).

Not in this ticket: an editor for recipes.

## Done when

- A new library shows the shipped stills under "Gerados" after the first start, with no network.
- An existing library gains them once, and nothing else in it changes.
- Delete one, restart: it stays deleted.
- One can be the background on the projector and a default background, and survives a restart.
- Fit: the header with four tabs fits at 1280×680 in pt-BR and en.
- White lyric text on every shipped still meets the contrast the guidelines ask for.
- `scripts/check.sh` passes.

## Notes from implementation

The design screen for this tab is in ticket 01 (`gerados`). This ticket is the product work.

Twenty-four recipes live in `crates/patmos-library/src/generated.rs`. The first twelve use
the richer hues of the design Imagens tiles and the animated samples: morning-sky blue,
wheat gold, calm-sea blue, bright blue, field green, dusk terracotta, pale sand, autumn,
olive, sunset, and a turquoise taken from Aurora. Six of those twelve are flat; six run
top to bottom. The original twelve dark stills follow. Names are colour or mood in pt-BR
and en (Céu / Sky, Dourado / Gold, …); none is named after an object the picture does not
show. Edges use a smooth vignette: an ease-out square on each axis, combined as
`1-(1-a)(1-b)`, reaching 280 px in. That leaves no corner seam and no hard inner
rectangle, and the middle of each side is no darker than the old linear rim ramp. A Bayer
8×8 dither of ±1 keeps a gradient from banding. `paint_rgb` / `paint_png` always give the
same 1920×1080 bytes. A library that already painted a still keeps that file.

White lyrics need at least 4.5:1 against the brightest pixel they can sit on. A template
may set lyric margins to 0, so the test checks every painted pixel of every recipe. Most
sample hues already clear that; wheat `[160,130,50]`, pale sand `[180,160,120]` and
Aurora's light `[47,208,200]` are darkened only as far as 4.5:1 needs (`[141,114,44]`,
`[131,116,87]`, `[30,131,126]`). Dourado and Bege therefore look a little darker than the
docked Imagens wheat and sand tiles.

The library paints a recipe once into the media folder, stores the pt-BR name, sets
`media.recipe`, records the id in `generated_stills`, and adds the file to the built-in
Fundos playlist. Schema step 20 adds those columns. A recorded recipe is left alone even
when its file was deleted. A later recipe that this library has not recorded is added once.
A library that already has the twelve dark stills gains the richer twelve once; those land
after the dark ones, because playlist order is insertion order. A new library lists the
richer stills first, then the dark ones. Painting, PNG encoding and the import copy run on
the `patmos-generated` worker; the window polls. The Gerados tab lists files with a recipe;
Imagens leaves them out. Names follow the language until the operator renames the file.
The design screen's Gerados fixture uses the same twenty-four, richer first, with Céu /
Sky on air.

`scripts/view-screenshots.sh fundos` writes `target/design/fundos/fundos-<state>-…`. Each
built Gerados PNG was opened next to the matching live `fundos-a-gerados` capture.

Look, built next to `fundos-a`:

- Gerados, 1280×680 and 1920×1080, pt-BR and en: twenty-four stills, richer hues first,
  names in the open language, Céu / Sky on air with the amber outline, playlist showing,
  five tiles at 1280 and eight at 1920. Programa says Fundo: Céu / Background: Sky. Header
  with four tabs fits. The first row is Céu, Dourado, Marinho, Azul, Verde, Terracota,
  Bege, Outono at 1920, and Céu through Verde at 1280. The colours match the Imagens
  sample tiles, with Dourado and Bege darkened for 4.5:1.
  Explained: colour and expand stay empty (08, 07). The live design tiles paint the same
  two-stop fills; the product tiles are the real 1920×1080 pictures, dithered and with a
  soft vignette at the rim. A full-size Céu still was opened: the corners fade without a
  diagonal seam, and the inner edge of the vignette is not a rectangle. `fundos-b` uses
  the tile-size slider; the built view keeps the position bar of `fundos-a`.
  Explained: the frozen `fundos-a-gerados` and `fundos-b-gerados` references still show
  the original twelve dark stills with Noite / Night on air. This review asked for the
  richer stills first; the live design screen and the built view follow that.

Choices the ticket and the review did not name: recipe ids (`ceu` … `turquesa`, then
`noite` … `nevoa`); which sample hue each richer still uses; edge amounts 40–56; the
worker starts on the first frame, not in `PatmosApp::new`; an existing library that
already holds the dark stills keeps them first and appends the richer ones.

Tests: `shipped_recipes_are_named_stills_of_both_kinds`,
`the_same_recipe_always_paints_the_same_png`, `a_dark_gradient_is_dithered_so_it_does_not_band`,
`a_vignette_has_no_corner_seam_and_no_hard_inner_edge`,
`white_lyrics_meet_four_five_to_one_where_they_can_sit`,
`a_new_library_gains_the_shipped_stills_once`, `a_deleted_generated_still_stays_deleted`,
`an_existing_library_gains_the_stills_and_keeps_what_it_had`,
`a_v19_library_gains_the_recipe_column_and_keeps_its_file`,
`a_recipe_this_library_has_not_recorded_is_added_once`,
`a_shared_library_gains_the_shipped_stills_once`,
`a_library_with_the_dark_stills_gains_the_richer_ones_once`,
`shown_name_follows_the_language_until_the_file_is_renamed`,
`gerados_lists_the_shipped_stills_and_imagens_does_not`,
`a_generated_still_is_a_background_and_survives_a_restart`,
`the_shipped_stills_are_painted_off_the_calling_thread`,
`gerados_lists_file_tiles_and_keeps_the_playlist`,
`the_header_fits_without_the_encaixe_at_1280_and_960_in_both_languages`.

Not verified: a live projector with a generated still, the phone remote, and colour search
(ticket 08). The dark twelve sit past the first Gerados row, so they were not in the
captured frames; their colours are unchanged from the first pass.

