# 15 One word for each thing

Status: built
Priority: P2
Size: S
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

The same thing has several names, so what a volunteer learns on one screen does not help on the next:

| Thing | Names today |
|---|---|
| Black | "Esconder tudo" (bar), "Preto" (monitor, phone) |
| Text style | "Modelos de letra", "Aparência da letra", "Modelo de letra", "Modelos" |
| Media group | "coleção" (Biblioteca), "playlist" (Fundos) |
| Delete | "Excluir", "Apagar", "Remover", "Tirar" |
| Announcement | "Anúncio", "Aviso" |
| On air | "AO VIVO", "NO AR", "Publicar", "Mostrar agora" |

## What

- "Limpar texto" and "Limpar fundo" are other actions and keep their names. The marks of ticket 51 change with the rest.
- Fix the words in GLOSSARY.md first, then the two catalogs and the phone's strings: **Preto**; **Aparência da letra**; **coleção**; **Excluir** (gone from the library) and **Tirar** (out of the run order or off the screen); **Anúncio**; **No ar**, with the action **Pôr no ar**.
- "Publicar com um clique" becomes "Um clique põe no ar".
- "Encaixe do arquivo" becomes "Como preencher a tela".
- "Adicionar em Fim do roteiro" is wrong Portuguese: "Adicionar no fim do roteiro".

## Done when

- A test fails if a retired word is in either catalog or the phone's files.
- All fit tests pass with the new words.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- The F3 key reads **Preto**, and **Tirar preto** while black is on (en: Black / Black off).
- Text style is "Aparência da letra" everywhere, run order items included (en: "Text look").
  "Modelo" now means only a run template. The looks of an animated background are "Estilos".
- "Excluir" for what leaves the library, a version, a checklist or template entry, or a deck
  image; "Tirar" for the run order and the screen. English keeps "Remove" for those.
- "Ao vivo" and "Live" became "No ar" and "On air" everywhere, the phone included.
- With no section chosen, the library says "Adicionar no fim do roteiro" (its own string).
- The retired-word test (`i18n.rs`) skips the search synonyms (`find-words-*`): they are what
  people type.
