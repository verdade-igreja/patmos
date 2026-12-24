# 09 Generated stills: backgrounds made from recipes

Status: open. Asked by Gustavo on 2026-12-24.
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

