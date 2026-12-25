# 13/13 "Favorito" reads like the other menu entries

Status: done (2026-12-24).

## Problem

Found clicking through the running app. In a fundo animado's menu "Favorito" sat indented, leaving room for
a tick, while every other entry was a flush action.

## What

The entry is an action like the others, with no tick column: "Favoritar", or "Tirar dos favoritos" on a look
that already is one. Same in the Fundos panel and in the Fundo page.

## Done when

- `scripts/check.sh` passes.
