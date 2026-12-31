# 26 Error messages a volunteer can act on

Status: built
Priority: P2
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

`library_notice` (`app/mod.rs:2702`) shows the internal error, in English and technical, inside a Portuguese sentence. Others name command-line options ("Use --output-monitor", "Indisponível com --windowed"). The notice's close label is "Fechar" in the English interface too (`view/shell.rs:1399`).

## What

- Every library error maps to a sentence that says what happened and what to do. The technical text goes to the log only.
- Unknown errors: "Não deu certo. Nada foi perdido. Tente de novo; se repetir, veja Configurações ▸ Atualizações ▸ Abrir arquivo de registro." Say "nada foi perdido" only where that is true.
- No message names a command-line option.
- "Instale o ffmpeg para exportar um vídeo." asks a volunteer to install a tool. Ship what the export needs with Patmos. If its licence or size prevents that, dim "Exportar vídeo…" with the reason before anyone fills in the form.
- The close label comes from the catalogs.

## Done when

- A test covers every `LibraryError` variant: it has its own text, in both languages, without the internal string.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

- One sentence per `LibraryError` (`crates/patmos/src/errors.rs`); the internal text goes to the log only. File errors also tell apart a full disk, no permission and a missing file.
- The other places that showed raw errors (start-up, import, export, remote, OBS, background picture, open folder) use fixed sentences too.
- "Exportar vídeo…" is dimmed when the computer has no ffmpeg, and the Fundo page line says why. ffmpeg is not shipped with Patmos: it would add tens of MB to every installer for a rarely used export.
- `--windowed` is no longer named: "A janela de saída está em modo janela: arraste-a para a tela certa."
- The notice's close label comes from the catalogs.
