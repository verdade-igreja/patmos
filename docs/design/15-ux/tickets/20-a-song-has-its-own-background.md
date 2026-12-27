# 20 Give a song its own background

Status: built
Priority: P1
Size: M
Blocked by: none
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-background-*.png`

## Problem

Task 4 in principles.md is "change a song's background". The library stores a background per item and the output honours it, but no screen sets one: the app's only call to `set_item_background` clears it (`run_column.rs:539`). A click in Fundos sets one override for everything, which also wins over an item's own background. Operators must swap backgrounds by hand at each song.

## What

- The Fundos tile menu gets "Usar só em <música aberta>". The run-order row and the centre "⋯" get "Fundo desta música…", which marks Fundos as choosing for that song until a tile is clicked or Esc.
- It also accepts a fundo animado. If the storage takes only media, say so here and split that part into its own ticket.
- The header of Fundos always says where the choice goes: "Fundo de todo o roteiro" or "Fundo de Manhã no monte".
- A background chosen for the whole run order stays, as today, until it is changed. An item with its own background shows its own, and the next item without one goes back to the run order's. A church that never sets a song's background sees no change.

## Done when

- Tests: two songs with their own backgrounds go on air in turn and each shows its own; a song without one, after a song with one, shows the run order's; "Usar fundo do roteiro" clears it.
- Setting the background of a song that is not live changes nothing on the wall.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

An item's own background now comes before the one chosen for the run order (`resolve_background`). It was the other way round, so an item background set by an older version is seen again. Its key is marked (`BackgroundKey::own`), so a fundo animado, which belongs to the whole run order, does not cover it.

- The header says where a click goes, and the click goes there. While the open song has its own background, a click on a tile changes that song only. "Usar o do roteiro" takes it back.
- The choice ends with a tile, Esc, a click on the field, another song, or Fundos folded or covered by a page.
- Amber is what is on the wall. The other marks are "Do roteiro" and "Desta música".
- Ctrl/Cmd+Z takes back a song's background. If that song is on air, the wall follows.
- The storage takes only media, so a fundo animado for one song is ticket 87. A click on one while choosing says it can only be for the whole run order.

Look: `scripts/view-screenshots.sh ux-background-built`, beside `../reference/ux-background-*.png`. Differences from the reference:

- The real header also has the tabs, the playlist, the search and its other buttons, so the field sits after the playlist.
- Below about 1600 points of strip (1280x680 and 960x510) the field does not fit. "Todo o roteiro" or "Só esta música" is said under "Fundos", and while choosing, the field covers the rows button and "Novo fundo".
- At those sizes "Usar o do roteiro" is only in the tile's menu; the song's "⋯" has "Usar fundo do roteiro".
- The tile menu keeps its real entries (Tirar fundo, Encaixe, Visualizar) instead of the draft's Renomear and Excluir.
