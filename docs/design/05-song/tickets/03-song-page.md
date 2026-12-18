# 03 The song page

Status: open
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
