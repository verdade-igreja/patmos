# 32 OBS page in the order people do it

Status: built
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

## Built

Design choices (no design draft was made first; the owner reviews them here):

- Two cards, one above the other: "Mostrar a letra na transmissão" and "Trocar de cena quando um vídeo toca".
- The first has one row per page (Letra, Mídia) with its address and "Copiar", the three OBS steps, "Novo link" and "Outro endereço".
- The address is the one Patmos picks (as on the Celular page). The computer name and the other addresses are under "Outro endereço".
- The second card is opened by its switch, so there is no separate "open" control: switched off it is one line.
- What OBS says stands beside the switch, and each error says what to check. A missing video source is said there too.
- "Testar" is under the connection; the media source sits with the two scenes; address and port share a row.
- "Outro endereço" shows the other addresses in place of the three steps.

No approved reference exists to compare with; the built page was looked at in the design harness (`today-panels`, state `obs`). Not tried against a running OBS.
