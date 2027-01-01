# 04 Stay light

Status: done
Blocked by: none

## Why

Nothing says how big or slow Patmos may get. A release build of 2026-12-27 was 228 MB on Linux, with line tables.

## What

- Measure: time to the window, memory idle and with a video on air, processor use idle, size of each installer.
- Find what weighs most (debug lines, shipped pictures, libraries) and propose what to cut, with the gain of each.
- Set a limit for each number.

## Done when

- Numbers, limits and proposals are written here. Cutting anything a person would miss waits for the owner.
- A check fails when a limit that can be measured on CI is passed.

## Notes from implementation

Measured 2027-01-01. `scripts/measure-weight.sh <release binary>` runs on a virtual screen with software rendering, so time, memory and processor use are higher than on a graphics card.

| What | Now | Limit | Checked by |
| --- | --- | --- | --- |
| Windows installer (0.15.0) | 49.5 MB | 60 MB | the release workflow, which fails |
| Linux program without debug lines | 48 MB | 55 MB | the script |
| Time to the window, empty library | 0.3 to 0.5 s | 1 s | the script |
| Memory idle | 320 to 368 MB | 450 MB | the script |
| Processor idle, one thread | 11 to 12 % | 20 % | the script |

The installer holds `patmos.exe` and `libmpv-2.dll`. Memory with a video on air was not measured on its own; ticket [07](07-a-long-service.md) has the long run.

Idle, the window redraws once every 2 s, when the monitor list is read (`screen_watch.rs`, `poll_screens`). That is the 11 % in software rendering. Nothing else redraws.

## Proposals

Nothing was cut.

| Proposal | Gain | Cost |
| --- | --- | --- |
| Thin link-time optimisation and one code unit, in the release workflow only | Linux program 48 to 43 MB | a release build of about 4 minutes on 16 threads; not timed without |
| Drop the shaders of looks no longer in use | memory after browsing every look; ticket 07 saw 219 MB grow to about 940 MB, not all of it shaders | a look shown again is built again, with a short wait |
| Redraw on a monitor change only, not every 2 s | idle processor, small on a graphics card | the screen code is delicate |

The shader one is worth measuring first: it matters on a church computer with 8 GB.

