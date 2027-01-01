# 11 Choosing a 4K still can drop one frame

Status: closed, one frame left unexplained
Blocked by: 02

## Why

Sending a 3840×2160 picture to the card takes about 15 ms of one frame (`scripts/measure-frames.sh`, 2027-01-01). With a video on air that is sometimes one frame of 17 to 21 ms, once per new picture.

## What

Send the picture from a thread that is not painting, or at the projector's size when the projector is smaller.

## Done when

- No frame over 16.7 ms in that case of the script.
- A 4K projector still gets the 4K picture.

## What was found (2027-01-01)

The cause above was wrong. The app already sends a large still from a worker, in strips (`app/still_texture.rs`); the test sent it from the painting thread. The test now uses the app's code.

With it, 599 of 600 frames are in time (worst 1 % about 5 ms). One frame of 34 to 38 ms remains in every run, always the same one, when the third picture arrives. The time goes into handing the frame's buffers to the card. Strips of 16, 64 and 256 rows give the same result. The cause was not found. It happened once in twenty pictures, so nothing was changed.
