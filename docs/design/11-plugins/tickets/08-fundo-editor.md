# 08 Fundo animado: "Todos os ajustes" and "Novo fundo"

Status: done
Blocked by: 07
Design: ../reference/plugins-fundo-edit-<lang>-<h>.png, ../notes.md#the-editor-fundo-edit

## What

The full editor, one button away from the quick path. Draft: `edit` in `view/settings_design.rs`.

- The page swaps for it inside the same panel. Head: Ghost "Fundos" with CaretLeft (back, keeps
  the draft's changes in the quick panel), title "Todos os ajustes: <nome>".
- Left: the large moving preview, 16:9, and its caption. Right, `EDIT_W` column, from the top:
  **Movimento de fundo** (kit `Select` of today's scenes, replaces the step arrows), **Cor do
  fundo**, **Cor da luz** (`Swatches`), **Brilho** (Escuro … Claro) and **Velocidade** (Calma …
  Rápida) kit `Slider`s with `END_W` (56) words, **Nome** (text field).
- Bottom row: Ghost **Exportar vídeo…** left; Secondary **Salvar** (`save`) and blue **Usar agora**
  (`put_live`) right.
- Opened from "Todos os ajustes…", the tile menu's "Editar…", and **Novo fundo…** (the default
  recipe, empty name; Salvar names it from its scene as today).
- Today's design column (hex fields, step arrows, three buttons) goes.

## Done when

- Behaviour: tests that Salvar keeps without touching the projector; that Usar agora puts it live;
  that "Fundos" returns with the changes still in the quick panel; that Novo fundo starts from the
  default recipe.
- Fit: 1280×680 and 960×510, both languages.
- Look: the reference against `plugins-built`. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- Look check against `plugins-built` `fundo-edit`: the scene control is the kit `Select`
  (text left, caret right) where the draft drew a button with a caret on the left; the title
  and the name field say "Raios de luz · roxo", the variation's name, where the draft said
  "Raios de luz". Everything else matches.
- "Velocidade" runs Calma (40 s loop) to Rápida (4 s). Salvar and Usar agora store the typed
  name, else the variation name, else the stock key (so a stock look keeps translating).
- Novo fundo starts from `Recipe::default()` with no name; the quick panel calls it
  "Novo fundo" until it is saved.
