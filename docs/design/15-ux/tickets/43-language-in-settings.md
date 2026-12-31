# 43 Choose the language in the app

Status: built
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

## Built

- "Idioma" is its own row under Sistema (and in the Configurações menu and the search), with "Português" and "English" side by side.
- It applies on the next start, not at once; the page says "Vale na próxima vez que o Patmos abrir."
- The first start stores the system's language. A library used before this change stays in Portuguese, whatever the system says.
- `--lang` wins for that run and is not stored.
- New dependency: `sys-locale`.
