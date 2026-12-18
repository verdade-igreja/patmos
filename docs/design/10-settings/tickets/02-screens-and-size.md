# 10/02 — Telas: the screens drawn, a test pattern, and Tamanho

Status: done
Blocked by: 01
Design: ../../wireframes/reference/wire-settings-{pt-br,en}-680.png (the right side),
../../wireframes/flows.md (scale research), ../notes.md.

## What

1. **Tela da igreja** (the Output topic's body, `view/settings.rs`): the monitors drawn side by
   side as small 16:10 screen shapes (dark face, a little stand under it), each with its name
   (strong) and resolution (small, soft) under it; at most ~190 design points wide each. The
   chosen output screen is outlined in accent blue (2 px); clicking another one chooses it
   (today's intent for picking the monitor). Keep today's "O Patmos abre nesta tela da próxima
   vez." hint if it still applies.
2. **"Mostrar teste na tela"** button under them: while held on, the output window shows a test
   pattern (a simple grid with the screen name and resolution in large text, drawn with the
   output's painter) instead of the program; pressing again (or leaving the page) turns it off.
   It is a toggle button (kit `Button` with `on`). If the output window is not open, the button
   is disabled.
3. **Troca da letra**: today's "Transição da letra (ms)" field becomes a kit slider (0–600 ms)
   with the numeric field (about 76 points) at its right, on one row with the label on the left.
   Same setting, same limits as today.
4. **Esta janela** (a second heading on the same page, after a 1 px soft rule):
   "Tamanho" with a joined pick-one (`patmos_kit::segmented`): Automático · 100 % · 125 % · 150 %,
   and under it the small soft hint "Automático: maior em telas grandes (1,5× em 1920×1080)." /
   "Automatic: larger on big screens (1.5× at 1920×1080).". Stored in the app's preferences
   (where the other UI prefs live) and applied at once.
5. **Scale**: `patmos_kit::Metrics::MAX_SCALE` becomes 1.5. `window_metrics` takes the size
   choice: Automático = `min(w/1280, h/680)` clamped to [MIN_SCALE, 1.5]; a fixed size is a
   ceiling: `min(fit, choice)`. Update `window_metrics`' doc and tests. Fix every test or
   layout that assumed the scale stops at 1.0 (the top bar fold works in design points and
   stays right; check the kit gallery `SCALES`). Screens at 1920×1080 now draw the 1280×680
   design at 1.5×: that is intended.

## Done when

- Tests: the scale for each choice at 1280×680, 1920×1080 and 2560×1440; a fixed size never
  exceeds the fit; clicking a screen picks it; the test-pattern toggle gives its intent and is
  off without an output; the Tamanho control rects do not move with the choice.
- `today-panels` output screenshots match the wireframe's right side; copy them into
  `../reference/` (replacing 01's copies).
- `scripts/check.sh` and clippy 1.100 pass.

## Notes from implementation

- At 1920×1080 the window draws the 1280×680 design at 1.5×. The four menu roots stay visible: they fold only under 1100 design points. The wireframe's bar is folded. The live shell stays the current one: the Fundos strip, and the F-keys in the bottom bar.
- "Tela da igreja" and "Esta janela" use the kit's small-caps section header, so they read TELA DA IGREJA and ESTA JANELA. The wireframe uses sentence case. Same heading as the rest of this page.
- "O Patmos abre nesta tela da próxima vez." stays, under the screens and above the test button. The wireframe leaves that sentence out.
- The test button is as wide as its label. It is dimmed when the output window is closed. While it is on, the output window paints a black 8×8 grid with the screen name and the resolution, and turns that off on leaving Telas or when the output window closes.
- The lyric field shows the stored number (180), as today's field did. The wireframe writes "180 ms". The slider covers 0–600 ms. A number the field still accepts above 600, up to 2000, pins the thumb at the right end.
- "Tamanho" sits on the line above the pick-one. Beside the label, four equal segments are too narrow for "Automático" in this body (the list is 280). The pick-one uses the full width of the body, and the word fits. The rect does not move with the choice.
- Each screen is a dark card, 16:10, at most 190 design points wide, with a small stand, the name in strong body text and the resolution in small soft text. The chosen screen has an accent outline of 2 design points. A windowed output still shows the windowed sentence and no drawn screens.
- A fixed size is a ceiling: the window never draws larger than the fit. Automático is 1.5 at 1920×1080 and at 2560×1440, and every choice is 1 at 1280×680.
- There is no vertical rule between the list and the body, and the list stays 280. The numbered badges on the wireframe are critique marks. Same as ticket 01.
- Fundo animado fits the settings body: on a narrow body the filters take two rows, "Novo fundo…" sits on the head, the grid keeps at least two columns, and the quick panel sits under the grid without the large preview. "Usar agora" and "Todas as configurações" share one row there. The head status ellipsizes beside those two buttons.
