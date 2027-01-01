# 02 Long jobs do not hitch the output

Status: open
Blocked by: 01

## What

With a video on air, measure the output during: importing a large folder; making missing thumbnails; choosing a 4K still; exporting a video (16-library/06); opening the library on "Fundos animados" (16-library/04).

## Done when

- Each case has its number here, measured as ticket 01 does.
- A case that drops a frame is fixed, or has its own ticket with the cause.
- A test holds each fix: the window thread goes on while the job runs.
