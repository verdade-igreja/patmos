# 16 One library: find it, work on it, make something new

Status: **approved by the owner on 2026-12-30** ("do all those design upgrades and put on main").
Each ticket says whether it is built.

Asked for by the owner: "a unified place to work with any kind of file, media, so images, videos,
the generated videos and generated images, the recipes, lyrics, everything as one way to find them
and to search and to work on them and then to create new stuff."

Draft: `crates/patmos/src/app/design/ux/library.rs`, screen `library-new`. Pictures:
`scripts/view-screenshots.sh library-new`.

## What is wrong today

- The library is five tabs, and each looks and works in its own way: rows, tiles, a preview for songs only.
- "+ Nova música" and the other rows that make something stand after the last row (`rows`,
  `view/library.rs`), so in a full library nobody sees them.
- The section is chosen top right ("Adicionando em…") and the button that uses it is bottom right.
- Fundos animados are not in the library at all. They are in the Fundos strip, in
  Configurações ▸ Fundo animado, and in a sheet.
- An image or a video made from a fundo animado does not say where it came from.

## The page

One page in the centre column, as today, with the run order and Programa in sight.

1. **Search and "Criar"**, on one line. The search has the keyboard when the page opens. It finds
   by name, author, a line of the lyrics, the kind, and a colour.
2. **The kinds:** Tudo · Letras · Imagens · Vídeos · Fundos animados · Slides · Anúncios. They
   narrow what is shown and keep what was typed. While something is typed, a kind with no result is dim.
3. **The wall.** Every item is a 16:9 picture of what the projector would show: a song is its first
   slide on its background. Under it, the name and one line: the author or the kind, "No roteiro",
   or the line of the lyrics that was found. A mark in the corner: moves, plays for 0:32, has 6 pictures.
4. **The pane** is always about the chosen item, and holds everything that can be done with it.
   "Editar" is by the name. "Mostrar agora" and "Adicionar em Louvor" are at its foot, and the
   section is chosen from the caret of that same button.

"Editar" keeps the page: the wall becomes a large preview, and the pane becomes the tools of that
kind. Esc goes back to the wall, to the same place. Editing never changes the projector.

"Criar" makes something new. "Criar a partir deste" makes something from the chosen item: a fundo
animado gives an image, a video or a variation; an image gives slides or lyrics over it. What is
made is chosen on the wall, with "Desfazer". "Ligado a" goes from an item to what it was made from
and to what uses it.

## Choices

Taken on the owner's go-ahead to the recommendations; any of them can change with the pictures.

- **"Recipes" are the fundos animados.** Lyric looks and run order templates stay where they are.
- **Letras opens as a list**, the other kinds as tiles. The switch is kept for each kind.
- **Order and filters are one button** ("Usados há pouco"), with the order, one collection, and one
  colour. In a small window it is an icon, because the seven kinds need the line.
- **The library takes the place of** Fundos expanded and of Configurações ▸ Fundo animado. The
  Fundos strip stays, for use during a service. This replaces the plan of
  [15-ux/47](../15-ux/tickets/47-one-place-for-animated.md), which put it in Fundos expanded.
- **The 136 models** are under the preview while a fundo animado is edited, and are not on the wall:
  there they would hide what the church made.
- **The words:** "Letras" for songs in the library, since images and slides stand beside them. "Usar
  como fundo" for everything that can be one.

## What the code does not have yet

- **A song has no background of its own.** `items.background_media` belongs to an item of a run
  order. The song tiles with a picture and "Fundo desta música" need ticket 07.
- **An item's background cannot be a fundo animado**: [15-ux/87](../15-ux/tickets/87-a-fundo-animado-for-one-song.md).
- **"Usados há pouco"** has no stored date, except for announcements (`announcements.last_used`). It
  can come from the run orders (`events.date` with `items`). Ticket 01 checks it.
- **Where a made file came from:** a still keeps its recipe (`media.recipe`); a video keeps only its
  digest (`made_videos`). "Ligado a" needs ticket 06.
- **PDF** is [15-ux/57](../15-ux/tickets/57-pdf-as-a-deck.md). "Trazer do computador…" names it only once that is built.

## Open

- **open** The English tab says "Moving", short for "Moving backgrounds", to fit 1280×680.
- **open** 960×510 is not drawn. The page there is 0.75 of the 1280×680 one, as elsewhere; ticket 02 checks it.
- **open** Choosing several items (Shift, Ctrl/Cmd) works as today. The pane then says how many, and has only what works on all of them.

## References

`reference/library-new-<state>-pt-br-<1080|680>.png`

| State | Shows |
| --- | --- |
| `all` | The wall, a song chosen |
| `typed` | "ceia": five results of four kinds, one by its lyrics |
| `nothing` | Nothing found: make it |
| `songs` | Letras, as a list |
| `fundo` | A fundo animado chosen |
| `create`, `order`, `target` | The three menus |
| `made` | An image just made from a fundo animado, with "Desfazer" |
| `edit-song`, `edit-fundo`, `edit-image` | Work on one item |

The fundos animados in the pictures are painted by the real engine. The photos are drawn.

## Tickets

| | Ticket | Size | Blocked by |
| --- | --- | --- | --- |
| 01 | [One list of everything](tickets/01-one-list-of-everything.md) | L | |
| 02 | [The wall](tickets/02-the-wall.md) | L | 01 |
| 03 | [The pane](tickets/03-the-pane.md) | L | 02 |
| 04 | [Fundos animados on the wall](tickets/04-fundos-animados.md) | M | 03 |
| 05 | [Criar](tickets/05-criar.md) | M | 03 |
| 06 | [Make from this, and what goes with what](tickets/06-make-from-this.md) | L | 04, 05 |
| 07 | [A song keeps its own background](tickets/07-a-song-keeps-its-background.md) | M | 15-ux/87 |
| 08 | [Work on an image, a video, slides, an announcement](tickets/08-edit-media.md) | M | 03 |
| 09 | [Work on lyrics](tickets/09-edit-lyrics.md) | M | 03, 07 |
| 10 | [Work on a fundo animado](tickets/10-edit-fundo-animado.md) | L | 04 |
| 11 | [Take the old places away](tickets/11-take-the-old-places-away.md) | M | 04–10 |

01 to 05 already give one place to find and make everything. Each one lands on its own, and the app
works after each.
