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

## What was found (2027-01-01), still open

- The frame is submitted within a few milliseconds and the graphics card finishes it 80 to 145 ms later: the wait is on the card.
- Without an export, 7200 frames had no such stall.
- It comes and goes: two series of 7200 frames had 3 stalls each, then four series of the unchanged code had none. So no change could be shown to work.
- ffmpeg held to 4 threads still stalled. A 12 ms pause between export frames gave none in 3 series, which proves nothing given the above.

Next: find a way to make it happen on demand before changing anything.
