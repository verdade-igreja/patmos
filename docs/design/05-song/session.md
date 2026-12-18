# 05 Song: design session

The owner's answers, 2026-12-17, given before any draft. Inputs: today's panels (`today-panels`
states `songs-detail`, `song-editor`, `song-editor-new`, `arrangement`) and the wireframes
`wire-song` and `wire-song-new` ([wireframes](../wireframes/notes.md), markers 7–12).

1. **One song page.** The song detail, "Editar versão" and "Editar arranjo" become one page in
   the centre column. Lyrics are on the left; the arrangement chips and the slides are on the
   right; the version switch sits in the header. The page saves by itself, Ctrl+Z undoes, and
   "Pronto" (Esc) leaves.
2. **Sections are `[Verso]` lines.** The lyrics are plain text. A line such as `[Verso]`,
   `[Refrão]` or `[Ponte]` starts a section. The order of the sections lives only in the chips
   row; nobody types it. The `## V1 Verso` codes and the "Arranjo:" line go away.
3. **A new song starts from the paste.** "Nova música" is its own page: paste anything; Patmos
   takes the title from the first line and the sections from blank lines and "Refrão:" labels,
   and the volunteer only checks. The main action is "Salvar e adicionar em <seção>".
4. **The flow graph is hidden.** Today's "Verso ×2 → Refrão ×2 → Ponte" graph is not developed
   now. It stays in the code as a hidden feature, off by default, and the song page does not
   show it. The chips row is the one picture of the order.
5. **The song page opens in the centre column.** The run order stays on the left and Programa /
   Próximo on the right, so the volunteer always sees what is on the wall. At 1280×680 the page
   has 724 points. The song page is the first "centre page"; Fundo animado, settings and the
   library still open as the big sheet and move in their own parts.

## First draft review (2026-12-17)

Design screen `song` (states `page`, `new`), drawn inside the approved frame (`bars.rs`).

6. **Title and author live in the header**, next to "Voltar", and are edited right there. No
   Título / Artista / Tom fields in the body. **Tom is removed** from both pages.
7. **The arrangement is a list of sections with their first line** ("Verso 1 · O vento abre a
   porta"), dragged to reorder and out to remove, "+ Adicionar seção" at the end. Not bare chips.
8. **Nova música keeps both buttons**: "Só salvar" and "Salvar e adicionar em Louvor".
9. **The live song keeps running while a page covers the centre.** A surprise song is often
   built while another is on the wall.
   - The right column shows the live song's slides as compact text rows under Programa, the one
     on the wall in amber; a click puts any slide up. They replace the Próximo picture, which the
     owner finds not useful.
   - Alt + ↓ / Alt + ↑ (⌥ on a Mac) move the live song even while typing, and Page Down / Page
     Up do too. The bottom bar shows the Alt keys at its right end while a page is open (Mac
     laptops have no Page keys). Alt + ← / → is avoided: on a Mac it jumps by word in a text box.
10. **A finished surprise song goes in after the live item and is selected, ready.** Nothing
    goes on the wall by itself; the volunteer clicks its first slide.
11. **The song graph stays hidden** (owner, again): it will be developed later.
12. **Approved as is** (2026-12-17), with Tom removed. The live song's text rows replace the
    Próximo picture **always**, not only while a page is open.
