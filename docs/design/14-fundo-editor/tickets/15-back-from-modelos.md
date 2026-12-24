# 15 Back from Modelos

Status: done (2026-12-24).
Blocked by: 09

## Problem

Found looking at the 09 screenshots. Modelos replaces the editor body and nothing on screen leads back:
only Esc does, and the one button in sight, "Fechar", closes the whole editor.

## What

A "Voltar" button at the left of the Modelos bar, before the search field. It returns to the editor with
the draft as it was. Esc keeps doing the same.

## Done when

- The view test clicks it and gets the close intent.
- The Modelos screenshots show it and the bar fits at 1280×680, in pt-BR and en.
- `scripts/check.sh` passes.
