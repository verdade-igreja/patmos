# 14 Microphone beat following (deferred)

Status: open. **Do not start until Gustavo says so** (approved 2026-12-22 as "build later").
Blocked by: 12, and a new decision from Gustavo
Suggested model: Opus, spike first
Design: none yet

## What

**Deferred.** Gustavo chose typed BPM first (2026-12-22). A general "go" for this part does not start this
ticket: it needs its own yes.

The fundo's speed would follow the music heard by the microphone. church-backdrop does it in
`src/beat.rs`: a listener, a level meter, an averaged BPM with reset, and a lock on the beat.

Why it waits:

- It adds an audio-capture dependency, and a microphone permission on macOS.
- The sound in the room, with voices and several instruments, may confuse it.
- It would change what is on air by itself. Decision 1 says only "Usar agora" does that.

First step, if it is ever started: a spike outside the app that runs church-backdrop's listener on recordings
of real services and reports how often the BPM is right. Then ask Gustavo again, and split the work
into tickets.

## Done when

- The spike's numbers are written below, with a recommendation.
- Gustavo has decided whether it goes on.
- `scripts/check.sh` passes.

## Notes from implementation
