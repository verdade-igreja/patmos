# 05 One failure does not stop the service

Status: open
Blocked by: none

## Why

A panic after the window opens ends the program (`main.rs`, `resume_unwind`). Outside tests and design screens there are few places that can panic; the one to read first is `gpu_gate.rs`, which panics on any `wgpu` error. Then `app/keys.rs` ("live item"), `app/song_page.rs` ("a free name"), `patmos-obs/src/client.rs` ("live") and `patmos-core/src/markup.rs`. Panics inside libraries, and failures that are not panics (a dead thread, a lost surface), matter as much.

## What

- Read each of those, and what each worker thread does when it fails. Say which can happen with bad input, a lost device or a dead thread.
- A failure in a worker, the phone server or OBS becomes a notice; the output keeps its picture.
- A lost graphics surface or an unplugged projector recovers; list what only real hardware can prove.

## Done when

- A test makes each fixed failure happen and the output stays.
- The crash offer of 15-ux/48 still works.
