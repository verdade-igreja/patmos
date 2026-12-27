# 36 Plain words in the fundo editor

Status: open
Priority: P3
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

"Tap = 1", "Suavizar faixas", "Variação", "Força", "Matiz", "Velocidade ×" and "Tempos" need knowledge a volunteer does not have. "Velocidade" shows seconds, and a higher speed shows a smaller number.

## What

- "Tap = 1" becomes "Bater o ritmo". "Tempos" becomes "Batidas por volta". "Suavizar faixas" becomes "Suavizar degradê". "Força" becomes "Intensidade". "Variação" becomes "Desenho".
- "Velocidade" reads "volta em 16 s".
- Each control has a one-line tooltip that says what the eye will see.

## Done when

- Fit in both languages on the three tabs, at both sizes.
- `scripts/check.sh` passes.

## Notes from implementation
