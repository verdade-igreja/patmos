# A cheaper slide shadow: before and after

**Approved by the owner on 2026-12-22**, after seeing these pictures. Step A3 of
[thread-isolation-plan.md](../../../research/thread-isolation-plan.md).

A soft shadow was the whole text drawn 25 times (a 5×5 grid). It is now 9 times (3×3). A slide
with a shadow and an outline goes from 34 copies of its text to 18.

`before/` and `after/` hold the same files, from the output's own painter at 1920×1080
(`scripts/view-screenshots.sh slide-shadow <folder>`):

- `light` and `dark` are the background, with the shadow a text model starts with.
- `glow` is the widest blur a model can have, in yellow on dark. It is the worst case.
- `large` is size 1/8, `small` is 1/26.

What to look at:

- With the starting shadow the difference is small: at most 25 of 255 on a light background and
  5 on a dark one. The shadow reaches a little less far.
- With the widest blur the copies already showed as steps. With 9 they show more.
