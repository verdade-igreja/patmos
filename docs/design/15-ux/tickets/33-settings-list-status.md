# 33 Settings list: status you can read

Status: built
Priority: P3
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

The status is a small dot. On the selected row (solid blue) the dot cannot be seen, and red against green is all that separates broken from fine. The words exist ("sem conexão", "nova versão") but the list does not show them.

## What

- Rows that need a look show their word at the right, under the same reserved width. Fine and off rows show nothing.
- The selected row uses the soft blue of the other lists, so the mark can be read on it.

## Done when

- Fit in both languages. Every state has a mark besides colour.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- Only a row that needs a look says something: "sem projetor" (Telas), "sem conexão" (OBS), "nova versão" or "falhou" (Atualizações). The coloured dots are gone from the list.
- The words for fine and off rows (monitor name, sound device, "ligado", "conectado", "em dia", the look count) are not shown.
- "Projetor desconectado" is shortened to "sem projetor" in the list, to fit the reserved 92 points.
- The open row uses the soft blue fill with the normal text colour.
- The dot on the Configurações menu root is unchanged.
