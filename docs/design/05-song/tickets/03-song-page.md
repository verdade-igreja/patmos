# 03 The song page

Status: done
Blocked by: 01, 02
Design: ../reference/song-page-<lang>-<h>.png, ../notes.md#the-song-page-page

## What

Draft: `song_page`, `header_left`, `arrangement`, `slide_grid` in `design/song.rs`. Replaces
`view/song_detail.rs`, `view/song_editor.rs` and `arrangement_sheet.rs` as what the volunteer
sees (their logic is reused).

- Header: Voltar; title and author edited in place; version pills, "+", Dots menu.
- Lyrics text area with muted `[…]` lines; the split `Segmented` under it.
- Arrangement rows with grip, name and first line; drag to reorder, drag out to remove,
  "+ Adicionar seção"; the chosen row outlines its slides.
- Slides grid, 3 or 4 across, updated as the lyrics change.
- Saves by itself; Ctrl+Z undoes; "Pronto" (Esc) leaves. The foot says "Alterações salvas".
- The song graph is not shown (`Visibility.graph` stays false, and the View menu loses its
  toggle while the graph is hidden). The graph code stays.

## Done when

- Tests: each rectangle is the same in every state (chosen row, version, saving); a drag
  reorders the steps; Ctrl+Z restores the last change; Esc leaves without a prompt.
- Look: render the page and compare with `song-page-*`. Every difference is fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

- The page is `view/song_page.rs` (drawing) and `app/song_page.rs` (state, save, undo). The
  design screen `song` / `page` now draws the built view on the draft's invented song.
- Saving is automatic: a drag, a removal, a new section or the split writes at once; typing is
  written 0.8 s after it pauses and when the page closes. An invalid song (no title) is not
  written; the foot says why in the danger colour.
- Ctrl+Z steps back up to 100 changes; typing in one box within 1.5 s is one step. Switching
  version clears the steps.
- The "+" pill is Duplicar: it copies the shown version as "Cópia n" and opens it. The ⋯ menu
  holds Renomear and Excluir versão. Aparência is left out: there is no per-song appearance yet.
- A later version's title and artist are written on the song's first version (they are the
  song's, not the version's).
- The arrangement graph stays hidden (`GRAPH_SHOWN` in `top_bar.rs`); the graph comes back later.
- The old song editor page stays only for Nova música and the version pick, until ticket 04.
- The lyrics box has a 20 px line height (`patmos_kit::LYRICS_LINE_H`) as in the reference.
- Compared with `song-page-*` at 1080 and 680, pt-BR and en: same places. At 680 the slide grid
  scrolls where the reference cut it at two rows.
