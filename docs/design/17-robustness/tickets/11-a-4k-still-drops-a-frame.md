# 11 Choosing a 4K still can drop one frame

Status: open
Blocked by: 02

## Why

Sending a 3840×2160 picture to the card takes about 15 ms of one frame (`scripts/measure-frames.sh`, 2027-01-01). With a video on air that is sometimes one frame of 17 to 21 ms, once per new picture.

## What

Send the picture from a thread that is not painting, or at the projector's size when the projector is smaller.

## Done when

- No frame over 16.7 ms in that case of the script.
- A 4K projector still gets the 4K picture.
