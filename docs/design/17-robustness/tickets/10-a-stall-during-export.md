# 10 A video export sometimes stalls the output

Status: open
Blocked by: 02

## Why

`scripts/measure-frames.sh`, 2027-01-01: in 2 of 10 runs the video on air waited up to 145 ms for a frame, in the middle of an export. Other programs were loading the machine then.

## What

Find the cause on an idle machine. Suspects, not checked: ffmpeg taking every processor thread; the export's graphics work queued ahead of the output's.

## Done when

- The cause is written here.
- 10 runs have no frame over 33 ms during an export.
