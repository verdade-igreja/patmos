# 66 The phone says when the computer refused

Status: built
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

## Built

- The line floats under the header for 5 seconds (or until a command is accepted), so nothing moves under the thumb.
- "O computador está com um editor aberto." and "O computador está gravando os tempos."; the server now answers "editing" or "recording" instead of "not_applicable" for those two.
- Other refusals (not applicable, item gone, too many taps, no answer) have their own short line; anything unknown says "Não deu certo. Tente de novo."
- The page marks nothing before the computer's answer arrives in the state, so a refused tap has nothing to revert.
- Web tests run with `node --test` (no packages); `scripts/check.sh` runs them when node is installed.
- Checked with screenshots in a headless browser, not on a real phone.
