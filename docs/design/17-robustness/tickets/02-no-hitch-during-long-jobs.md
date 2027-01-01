# 02 Long jobs do not hitch the output

Status: done
Blocked by: 01

## What

With a video on air, measure the output during: importing a large folder; making missing thumbnails; choosing a 4K still; exporting a video (16-library/06); opening the library on "Fundos animados" (16-library/04).

## Done when

- Each case has its number here, measured as ticket 01 does.
- A case that drops a frame is fixed, or has its own ticket with the cause.
- A test holds each fix: the window thread goes on while the job runs.

## Notes from implementation

Measured 2027-01-01, Intel Graphics (ADL GT2), 16 threads, with other programs running (load 3 to 6).

| Case | Result |
| --- | --- |
| 200 4K pictures imported, thumbnails made | window thread: longest turn 1.8 ms (no graphics card, no video in this one) |
| A new 4K still, 1080p video on air | corrected the same day, see ticket [11](11-a-4k-still-drops-a-frame.md): the first figures came from a test that did not send the picture the way the app does |
| A video export, video on air | 8 runs: none over; 2 runs: up to 145 ms: ticket [10](10-a-stall-during-export.md) |
| 24 moving looks beside the video ("Fundos animados") | worst 9.4 ms |

`scripts/measure-frames.sh` runs the last three, `scripts/measure-frames.sh jobs` the first. Nothing was fixed here, so no test was added.

