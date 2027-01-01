# 12 Memory after many videos

Status: open
Blocked by: 07

## Why

`scripts/soak.sh` on Linux, 2027-01-01: memory goes from 219 MB to about 620 MB after 50 videos opened and closed and about 940 MB after 250, then stays. Without videos it stays at 255 MB. Graphics memory as wgpu reports it, threads and open files do not grow.

## What

Measure the same on Windows, where the church's computer is. Then find what is kept: the player, the video textures, or the allocator holding freed memory. None of these was checked.

## Done when

- The Windows numbers are here.
- Memory after 50 videos is within 150 MB of memory after one, or the reason it cannot be is written here.

## What was found on Linux (2027-01-01)

Nothing Patmos keeps: it is mostly freed memory the C allocator holds. 250 videos opened and closed:

| Allocator | At the end | After `malloc_trim(0)` |
| --- | --- | --- |
| as it is | 805 MB | 581 MB |
| `MALLOC_ARENA_MAX=2` | 460 MB | 329 MB |

The first round is 216 MB. The releases ship only a Windows installer, and Windows has another allocator, so the app was not changed. Measure on Windows before deciding.
