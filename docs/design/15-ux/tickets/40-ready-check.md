# 40 "Tudo pronto?" before the service

Status: open
Priority: P1
Size: M
Blocked by: 05
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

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
