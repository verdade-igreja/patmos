# 07 A long service does not grow

Status: done
Blocked by: 01

## What

A scripted run of several hours' worth of actions: thousands of slide changes, videos opened and closed, library searched, fundos animados changed, phone connected and dropped. Record memory, graphics memory where it can be read, threads and open files.

## Done when

- The script is in `scripts/` and its first results are here.
- Anything that only grows is fixed or ticketed.

## Notes from implementation

`scripts/soak.sh`. First results, 2027-01-01, Intel Graphics (ADL GT2), 600 rounds in 189 s: 6000 slide changes, 600 videos opened and closed, 600 searches, every ready look drawn.

| Round | Memory MB | Threads | Open files | Graphics MB |
| --- | --- | --- | --- | --- |
| 1 | 219 | 29 | 224 | 33 |
| 100 | 780 | 30 | 224 | 25 |
| 250 | 952 | 30 | 224 | 25 |
| 450 | 925 | 30 | 224 | 33 |
| 600 | 937 | 30 | 224 | 33 |

Memory stops growing by round 250. Corrected the same day: it is the videos, not the backgrounds. The same 600 rounds with no video stay at 255 MB from round 150, and all 136 looks' shaders together take about 105 MB. Ticket [12](12-memory-after-many-videos.md).

Phone server, 100 starts and stops with 2000 connections: 3.3 MB and 2 threads before; 15 MB and 402 threads at the end; 10 MB and 2 threads 20 s later.

Not covered: the phone commands themselves, the output window, sound.

