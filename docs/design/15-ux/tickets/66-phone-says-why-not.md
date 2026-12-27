# 66 The phone says when the computer refused

Status: open
Priority: P2
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

While an editor is open on the computer, the phone's request to put another item on air is refused with status 400 (`patmos-remote/src/command.rs`). The page reacts only to 401 and to a lost network (`send`, `web/app.js`), so the tap seems to do nothing.

## What

- The page shows a short line for each refusal, in plain words: "O computador está com um editor aberto."
- The tapped item goes back to how it was.

## Done when

- Web tests: each refusal the server can send, and a request that works right after.
- `scripts/check.sh` passes.

## Notes from implementation
