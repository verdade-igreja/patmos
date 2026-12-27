# 32 OBS page in the order people do it

Status: open
Priority: P3
Size: M
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

The OBS page is a form with host, port, password, media source, two scene choices and up to six links with a "Copiar" each, all at once. "Links do navegador" repeats each link for each network address. The help lines sit after the fields they explain.

## What

- Two cards by purpose: **Mostrar a letra na transmissão** (one link, Copiar, and the three OBS steps) and **Trocar de cena quando um vídeo toca** (connect, then the scenes). The second is closed until opened.
- One link per kind, on the address Patmos picks. The others under "Outro endereço".
- "Conectado" and errors sit beside the switch, with the fix for each ("Senha errada: confira em Ferramentas ▸ Servidor WebSocket").

## Done when

- The seven connection states fit in both languages at both sizes.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation
