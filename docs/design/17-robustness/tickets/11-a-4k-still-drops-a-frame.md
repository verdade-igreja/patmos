# 11 Choosing a 4K still can drop one frame

Status: done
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

## The remaining frame (2027-01-01)

Cause: the card's memory. wgpu reserves it in blocks of up to 256 MB, and reserving the next one while a picture came in held the window's frame 25 to 38 ms. With every picture kept, as the app keeps them, it came back about every seven 4K pictures.

Fix: the app asks for blocks of 8 to 16 MB (`gpu_gate::reserve_small_blocks`). The test case now keeps its pictures and uses the app's setting.

| 600 frames with a new 4K still every half second | Late frames | Longest |
| --- | --- | --- |
| Before, pictures kept | 3 | 36 ms |
| After | 0 | 10 ms |

Measured on Linux (Vulkan) only.
