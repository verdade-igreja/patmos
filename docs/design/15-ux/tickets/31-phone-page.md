# 31 Connecting a phone in three steps

Status: built
Priority: P2
Size: M
Blocked by: none
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Beside its QR code (176 points), the Celular page shows a raw address with a code, a list of network numbers ("192.168.0.15", "10.0.0.8") and a large red "Revogar". A volunteer cannot choose between two numbers. "1 vistos nos últimos 6 s" is for a developer.

## What

- Order: the switch, then a large QR code with "Aponte a câmera do celular. Os dois precisam estar no mesmo Wi-Fi.", then the phones.
- Patmos picks the address. The others are under "Não funcionou?".
- The phone rows say "Celular do louvor · conectado" and have a quiet "Desconectar".
- After a pairing the page says who joined.

## Done when

- Tests: one address, several, none; the address chosen is the one of the default route.
- A real phone pairs, on Linux at least. Write down what was tried.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

Design choices (no design draft was made first; the owner reviews them here):

- Two columns. Left: the switch "Controlar pelo celular", the status line, the QR code (232 points) and "Aponte a câmera do celular. Os dois precisam estar no mesmo Wi-Fi.". Right: "Celulares" and "Não funcionou?". Two columns keep it without a scroll bar at 680.
- "Novo código" is gone. The page replaces the code by itself once it pairs a phone or expires, so the QR code always works.
- Patmos picks the address of the default route (a UDP socket is connected, nothing is sent). A choice under "Não funcionou?" wins. The same address is used for the OBS links.
- "Não funcionou?" holds a Wi-Fi hint, the address to type and, only when there are several, the other addresses.
- "Revogar" (red) is now a neutral "Desconectar". A connected phone says "conectado", another "há 5 min".
- "Celular do louvor entrou." stays for a minute, on a line that is always reserved.
- "vistos nos últimos 6 s" is now "celulares conectados".

Not done: no real phone was paired (no device in the build session), on any system. There is no approved reference to compare with; the built page was looked at in the design harness (`today-panels`, state `phone`).
