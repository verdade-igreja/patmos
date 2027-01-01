# 10 A video export sometimes stalls the output

Status: done
Blocked by: 02

## Why

`scripts/measure-frames.sh`, 2027-01-01: in 2 of 10 runs the video on air waited up to 145 ms for a frame, in the middle of an export. Other programs were loading the machine then.

## What

Find the cause on an idle machine. Suspects, not checked: ffmpeg taking every processor thread; the export's graphics work queued ahead of the output's.

## Done when

- The cause is written here.
- 10 runs have no frame over 33 ms during an export.

## What was found (2027-01-01)

Cause: the export gave the graphics card a whole frame as one job, and the video's frame waited behind it. The wait is on the card: a late frame was submitted within a few milliseconds and finished 35 to 145 ms later. Without an export there were none. It happens on demand with a 4K export of a heavy look: about 150 of 600 video frames late.

Fix (`patmos-backdrop/src/export.rs`): the export draws 128 rows at a time and waits for each band. The pixels are the same (`a_frame_drawn_in_bands_is_the_frame_drawn_at_once`).

| Video during an export | Late frames (over 16.7 ms) before | after |
| --- | --- | --- |
| 4K export, 6 rounds of 600 frames | about 150 a round | 0 (measured with 256 rows) |
| Full HD export, 10 rounds of 600 frames, 128 rows | 3 stalls in a typical series, up to 145 ms | 0, longest 6.9 ms |

Cost: a frame takes 16 instead of 12 ms to draw and read back at Full HD, 54 instead of 47 ms at 4K. On a 10 s loop that is 1 to 2 s more, before ffmpeg's own time.
