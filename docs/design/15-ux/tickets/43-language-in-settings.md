# 43 Choose the language in the app

Status: open
Priority: P3
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

English exists only through `--lang en` on the command line (`main.rs`). Someone who opens Patmos from an icon cannot change it.

## What

- Configurações ▸ Sistema gets "Idioma: Português · English". It is stored, and applies at once, or after a restart if that is much simpler; then the page says so.
- `--lang` wins for that run only. The first start follows the system's language, with Portuguese when it is neither.

## Done when

- Tests: stored choice, the flag over it, first start with three system languages.
- `scripts/check.sh` passes.

## Notes from implementation
