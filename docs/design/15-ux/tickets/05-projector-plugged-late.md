# 05 Notice when the projector is plugged in or drops

Status: open
Priority: P1
Size: L
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

The screens are listed once, in `resumed` (`monitors.rs:265`). Open Patmos before the projector is on and it says "Só há uma tela… Use --output-monitor", which a volunteer cannot do, and the projector never appears in Telas until a restart. The Telas row reads that same fixed list (`output_row`, `app/settings.rs`), so if the cable drops mid-service it still says the projector is there.

## What

- Read the screen list again when it changes (a slow check, about every 2 s, on the event loop thread; see docs/speed.md §1).
- The saved projector appears: the output opens on it, fullscreen, keeping what is live. A first-time screen: the notice bar offers "Usar como tela da igreja".
- The projector goes: Programa says "Projetor desconectado", the Telas row and the menu dot turn red. The output never jumps to the operator's own screen. When it returns, it resumes.
- The one-screen text becomes "Nenhum projetor encontrado. Ligue o cabo: o Patmos percebe sozinho."

## Done when

- Tests feed a changing screen list: absent then present, present then absent then back, reordered.
- By hand on Linux with `scripts/virtual-desktop.sh`, and with a real cable on Windows. Write down which were done.
- `scripts/check.sh` passes.

## Notes from implementation
