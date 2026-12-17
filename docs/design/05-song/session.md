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
