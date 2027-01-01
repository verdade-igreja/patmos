# 05 One failure does not stop the service

Status: done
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

## Notes from implementation

Fixed, each with a test:
- A save made after the database thread was gone was dropped, against its own comment. It is now written on the window thread.
- A decoder that panicked on one file ended the thumbnail or background thread, so every later picture stayed blank.
- Any graphics validation error ended the program. It is now logged (first 20) and the program goes on; out of memory and internal errors still end it.

Already held: the projector thread is restarted, and after three failures the output moves to the other window (`app/projector.rs`); a failed surface configure is retried (`gpu_gate.rs`); a request that panics in the phone server ends that request's thread only.

Read and safe, each guarded just before: `keys.rs` "live item", `song_page.rs` "a free name", the five in `markup.rs`, `client.rs` "live".

Only real hardware can show: a projector unplugged and plugged, a lost surface, a driver reset. Not done: an OBS thread that dies is not restarted or announced.

