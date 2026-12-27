# 40 "Tudo pronto?" before the service

Status: built
Priority: P1
Size: M
Blocked by: 05
Design: approved by the owner, 2026-12-27. Reference: `../reference/ux-ready-*.png`

## Problem

Problems show up only when the item goes on air. A video whose file is gone is noticed inside `go_live_video` (`app/live_video.rs:847`), in front of the audience. A missing projector, a muted output or the wrong sound device say nothing. The Som page has no way to test the sound.

## What

- Opening a run order checks it in the background: every file exists and opens, every song has slides, the projector is there, the sound device exists and is not muted.
- A row with a problem gets a small warning mark, with the reason in its tip. One automatic line, "Tudo pronto" or "2 itens com problema", opens the list. It must also show while the run order is locked, when the Checklist is hidden: the draft decides where. Each line has its fix ("Escolher o arquivo…", "Abrir Telas").
- Som gets "Testar som": a short tone on the chosen device. It is dimmed while a video is live.
- The check runs on a worker (docs/speed.md §1) and again when the run order or the screens change.

## Done when

- Tests: a missing file, a damaged video, an empty song, no projector, a missing sound device, all fine.
- "Escolher o arquivo…" repairs every item that uses that file.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

- `app/ready.rs` checks on its own thread, 0.6 s after the run order, a song, the media or the sound output changes. It decodes each image and opens each video once, and remembers the answer until the file changes. Nothing is checked while a video is on air: the change waits for its end. The projector and "Mudo" are read as they are, with no wait.
- The own background of a song and the run order's background are checked too.
- The sound is looked at only when the run order has a video: songs make no sound here, and a warning about it would be noise. A volume at zero counts as muted.
- "Escolher o arquivo…" replaces the file in the library (`Library::replace_media_shared`), so every run order, deck, background and playlist that used it is repaired. A file of the other kind is refused. The undo steps from before the repair are dropped, because they name the lost file.
- A deck with one bad image offers the file; with more, "Abrir o item".
- "Testar som" plays two notes (`patmos_video::play_tone`). It is dimmed while a video is on air, while it plays, and on mute, and says so.
- Found on the way: importing a file again when the library's copy had been deleted threw the operator's file away and repaired nothing. Now it takes the place of the lost copy.

Differences from the reference:

- The line's arrow is there when all is ready too: the list then says what was checked, and has "Conferir de novo".
- While the first check runs, the line says "Conferindo…". With an empty run order it is blank.
- With the left panel minimized the line is not seen.
- "Testar som" is in its own card under the volume.

Not tried: a real projector, a real sound output on Windows or macOS.
