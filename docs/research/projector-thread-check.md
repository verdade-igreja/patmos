# Checking the projector thread on a Mac and on Windows

The projector window is now drawn by its own thread. It was run on Linux only. These steps check
it on the two systems it was not run on. They take about 15 minutes. Use the second screen or the
projector you use on Sundays.

## 1. Build and start with the test on

Mac, in the repository:

    git pull
    cargo build --release -p patmos
    PATMOS_STALL_TEST=1 ./target/release/patmos

Windows, in PowerShell:

    git pull
    cargo build --release -p patmos
    $env:PATMOS_STALL_TEST="1"; .\target\release\patmos.exe

If it does not build, set the machine up as in the README first.

## 2. The stall test

1. Within 8 seconds, put a song live with the fundo animado or a video behind it, and leave it.
2. The operator window now stops ten times, 0.3 s each, over 20 seconds. **The projector must not
   stop.** Watch it.
3. Open `patmos.log` (Windows: `%LOCALAPPDATA%\verdade-igreja\patmos\data`; Mac:
   `~/Library/Application Support/org.verdade-igreja.patmos`) and find `stall test:`. It must say `PASS`.
   `UNCLEAR` means nothing was moving on the projector: start again and be quicker with step 1.
4. Do it once with the fundo animado and once with a video.

## 3. By hand (without `PATMOS_STALL_TEST`)

| Do | Must happen |
|---|---|
| Start with the projector connected | full screen on the projector, picture sharp and the right size |
| Change slides, F3 black, F5 freeze, F6, from the operator and with the projector window clicked | same as before |
| Put an image, a video background, a live video, an announcement and the test pattern on | same picture as the live monitor in the operator window |
| F7 off and on, three times | the window goes and comes back, no flash of another program |
| Choose the other screen in the settings, then back | it moves, full screen |
| Change the display scale (Windows: 100 % to 150 %) with a slide on | text sharp, right size |
| Unplug the projector and plug it in again | no crash. Note what happens to the window |
| Cover the operator with another window, then minimise it; each time F7 twice and change a slide, from the projector window or the phone | the projector goes on and obeys |
| With the fundo animado moving, drag the corner of the operator window around for 10 seconds | no crash. The log may say `the GPU was busy while a window changed size`: that is the repair working |
| Start with `--windowed` and drag the corner of the output | follows, no crash (some flicker is a note, not a failure) |
| Close the operator with a video playing | both windows go at once, no crash message |

## 4. Going back to the old window

The old way is still there for one release. It draws the projector on the operator's thread.

- Mac: `PATMOS_OUTPUT=viewport ./target/release/patmos`
- Windows: `$env:PATMOS_OUTPUT="viewport"; .\target\release\patmos.exe`
  (`Remove-Item Env:PATMOS_OUTPUT` to undo)

Patmos also goes back by itself when the projector thread fails three times in a row. The log then
says `the projector goes back to the operator window's thread`. The first lines of the log say
which one is in use: `output window: ...`.

## 5. Send back

- `patmos.log` of each stall test (the lines after `stall test:` name the system, the graphics
  card and the measured waits);
- every row of the table that was not as described, and whether it is also so with
  `PATMOS_OUTPUT=viewport`;
- the refresh rates of the two screens.

## What could go wrong there, and is not proven

- **Mac:** drawing to a window's Metal layer from another thread. wgpu asks the window whether it
  is covered from that thread too. A resize can flicker, because the picture is not tied to the
  system's own resize step.
- **Windows:** showing frames from another thread. A window whose program does not answer for
  about 5 seconds can be greyed out by the system, the projector's too.
- **Both:** wgpu holds a lock on the graphics card's queue while a window shows its frame. A
  driver that waits inside that call for the operator's screen would delay the projector by up to
  one frame of that screen.
- A graphics card that is reset or removed still ends the app, as before.
