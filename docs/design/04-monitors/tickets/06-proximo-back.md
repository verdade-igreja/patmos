# 06 Próximo comes back above the live rows

Status: open
Design: ../../wireframes/reference/wire-song-pt-br-680.png (right column), ../../wireframes/notes.md
line 22 ("Programa / Próximo stay on the right"), ./03-proximo.md (the first build and its captions),
../../05-song/notes.md "The live song in the right column".

Part 05 (commit 9b99f67) removed the Próximo picture and put the live rows under Programa. The
approved wireframes for parts 06–10 draw Próximo again. Both stay:

## What

- Under Programa: the heading "Próximo" / "Next" and its picture, as built by ticket 03 before
  9b99f67 removed it: the next slide painted into the picture (`paint_next_picture` in `app/mod.rs`),
  16:9, 1 px `border.subtle` outside, no info row, and the three captions from
  `right_column::next_monitor_caption` ("Nada depois", "Fim de <título>", nothing live). Recover
  that code from git (`git show 9b99f67^:<path>`) instead of rewriting it, and the i18n keys if
  they were removed.
- Size: same width as Programa, as in the wireframe (ticket 03 drew it at 2/3; the wireframe
  draws it full width).
- The live rows (`view/live_rows.rs`) move under Próximo and take what is left of the column. If
  fewer than about two rows fit, they are left out (zero rect). If the column is too short for
  Próximo itself, Próximo is left out as before and the rows keep the space.
- Still rule: the slots' rects do not depend on what is live.

## Done when

- Tests: shell split puts Próximo between Programa and the rows at 1280×680 and 1920×1080; the
  short-window cases; the three captions; Próximo paints the slide after the live one.
- `today-panels` screenshots show Programa, Próximo and the rows; copy
  `today-panels-songs-detail-{pt-br,en}-1080.png` to `../reference/proximo-back-*.png`.
- `scripts/check.sh` and clippy 1.100 pass.
