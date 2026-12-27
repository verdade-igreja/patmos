# 34 The phone during a service

Status: open
Priority: P2
Size: M
Blocked by: 01, 15
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The phone's page sleeps with the phone (no wake lock in `patmos-remote/web`), so the leader unlocks it at every verse. Live is blue there and amber on the computer. It has Preto but cannot hide the text or take announcements off, although the server already accepts the first. "Músicas" lists the whole library above the run order, which is what people want.

## What

- Browsers are expected to refuse a wake lock on plain http, which is what this page uses, so the main plan is a short line that explains the phone's own screen setting. Ask for the lock too where the browser allows it.
- Live is amber with a mark. The next slide has the same tag as ticket 10.
- "Roteiro" comes first in the sheet, then the library.
- A "Mais" button beside Preto holds Esconder texto and Tirar anúncios.
- Confirm on a real phone, before the draft, whether the lock is refused.

## Done when

- Web tests for the new commands, order and colours.
- Tried on a real Android phone and an iPhone. Write down which.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
