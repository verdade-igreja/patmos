# 04 Monitors and the Fundos strip: design session

Answers to the [critique](critique.md)'s questions, 2026-12-17.

1. **Fundos stays under the centre**: full width, one row of tiles that scrolls sideways, foldable,
   as today.
2. **Programa keeps only its outline.** No "AO VIVO" pill. The 2 px amber outline is on only while
   something is on the output and the projector is open; otherwise it is a 1 px neutral outline. A
   closed projector dims the picture and says "Projeção desligada · F7".
3. **Próximo is smaller**: two thirds of Programa's width, left-aligned under it.
4. **Background tiles follow the centre's switch** "Publicar com um clique": one rule (`view::on_air`)
   for everything that reaches the output.

Taken from the critique's smallest changes (the owner did not object):

- **What is cleared** (Preto, Sem texto, Sem fundo) is a badge at the right of Programa's heading,
  on `warm_fill` with `black_text`, the colour table's row for "output blacked or hidden".
- **The row under Programa** is always reserved: "Fundo: <name>" on the left (the name leaves the
  picture), Auto's state on the right. While Auto runs, a 3-point bar in `accent.base` sits at the
  top of that row; "Auto aguardando · aperte →" is in `text.primary`, strong. Frozen takes the
  whole row: "Congelado · F5" on `warm_fill` / `black_text`.
- **Próximo says why it is empty**: "Nada no ar", "Nada depois", "Fim de <song>".
- **The strip header** loses Preencher / Ajustar / Esticar / Original. Encaixe is in the tile's
  menu: "Usar como fundo", "Tirar fundo  F4", then "Encaixe do arquivo ›" and "Visualizar" (which
  replaces the hover preview button).
- **The chosen tile** has the amber outline and name while its background is seen. While the output
  is black or the background hidden, it has a neutral outline and its name reads
  "<name> · escondido".
- **A video tile** shows its frame with a small "▶" mark at the top left; the large play glyph goes.
  The frame itself (a decoded poster per video) is **open**: drawn as a grey stand-in until it is
  decided whether this part decodes one.

## Outside this part

The shortcut strip's label swaps ("Mostrar tudo", "Descongelar") are part 01's and are left as they
are; the frozen notice no longer names "Descongelar".

## The design screen

Screen `monitors` (`view/monitors_design.rs`, `design/monitors.rs`), drawn over today's window
(the `centre-today` fixture), at 1080 and 680. States: `idle`, `song`, `song-end`, `black`,
`frozen`, `no-projection`, `auto`, `auto-waiting`, `video`, `tile-selected` (switch off, a tile
selected while another is on air), `tile-menu`.
