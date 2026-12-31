# 92 Turn the projection off from Programa

Status: built
Priority: P1
Size: S
Blocked by: none
Design: direct, no draft

## Problem

Asked for by the owner, 2026-12-29: "let us turn off projecting on a screen. it should be a icon on the top left corner of the preview", and "I want the target screen to get free; as if patmos was off".

F7 and Ver ▸ Projeção already do this: the output window closes and the screen is free, while the item stays live in Patmos. Nothing on the main screen says so, and a volunteer does not guess F7.

## What

- An icon button in the top left corner of Programa's picture, `space::XS` in from both edges, `size::CONTROL_SM` square. It does what F7 does, both ways: `toggle_projection` in `app/mod.rs`. No second way to hide the output, and no confirmation, because the same button undoes it.
- The icon is Phosphor Regular "power", a new `Icon::Power` in the kit. Check the codepoint against the glyph names of the bundled font.
- `Variant::Secondary`, whose own fill keeps it readable over a light picture.
- The tip and accessibility label say what a click does: "Desligar a projeção e liberar a tela · F7" / "Turn the projection off and free the screen · F7", and "Ligar a projeção · F7" / "Turn the projection on · F7" while F7 has it hidden. The label follows F7's state (`projection_shown`), not whether a projector is plugged in.
- It is drawn after the picture and after the dim of a closed projector, so it is always in sight. `view::frame` runs before `paint_live_in`, so it cannot be drawn inside `monitors::show`.
- Its rectangle is the same on and off (the Still rule). The dimmed picture and its caption show the state.
- Disabled during a recording, when F7 does nothing either.
- It takes no click through a dialog, a menu or a sheet that covers Programa.
- Only on Programa, not on the centre's video picture.

## Done when

- Tests: a click hides the output and a second click shows it; the live item stays; the rectangle is the same in both states and inside the picture at 1280x680 and 960x510, in both languages; disabled while recording; a dialog keeps the click; it does not overlap the caption "Projeção desligada · F7".
- `scripts/check.sh` passes.

## Notes from implementation

- `show_projection` in `view/monitors.rs`, called from `new_frame` after the picture. The click becomes `Intent::ToggleProjection`, the same as the menu and F7.
- The kit's `Secondary` button has its own fill, so there is no plate under it.
- The built view was not compared in screenshots: the capture opens a window on the owner's screen. The owner checks the look.
