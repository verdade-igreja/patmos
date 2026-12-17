# 07 Fundo animado: the quick panel ("Usar agora")

Status: done
Blocked by: 05
Design: ../reference/plugins-fundo-<lang>-<h>.png, ../reference/plugins-fundo-changed-<lang>-<h>.png, ../reference/plugins-fundo-off-<lang>-<h>.png, ../notes.md#the-page-fundo--changed--off--menu--favorites

## What

The owner's mid-service path: open a look, change its colour, use it now. Draft: `quick` in
`view/settings_design.rs`.

- `EDIT_W` (380) column on the right: the moving preview (today's `paint_preview` on the draft),
  16:9; the name ("<nome> · <cor>" once changed); **Cor do fundo** and **Cor da luz** with
  `Swatches` (ticket 01) and their captions; `space::XL`; blue **Usar agora**, `Size::Lg`, full
  width; the note (three texts, in the notes); Outline **Todos os ajustes…** (ticket 08).
- A swatch sets the draft with `with_field` / `with_light`; the projector does not change.
  "Outra…" opens a kit `Prompt` with today's hex field.
- **Usar agora**: if the draft differs from the selected look, `put_live("<nome> · <cor>")`; the
  book keeps the original and adds the variation (the same picture again is the same entry);
  the new tile becomes selected. Unchanged and not live: `put_live` with its name. Disabled when
  live and unchanged.
- Choosing another tile drops unsaved swatch changes.

## Done when

- Behaviour: tests that a light swatch then Usar agora leaves the original entry untouched, adds
  one named "<nome> · roxo", and puts it live; that doing it twice adds one entry; that the button
  and note follow the three cases.
- Fit: 1280×680 and 960×510, both languages.
- Look: the three references against `plugins-built`. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- `fundo-changed` is pixel-identical to the references. "Outra…" opens a kit `Prompt`
  (`#rrggbb`); a bad colour keeps the prompt open with the error.
- The variation is named "<nome> · <cor>" by the light colour's word, also when only the field
  colour changed (owner's answer, 2026-12-17). A typed colour takes the nearest light's word.
- Usar agora with an unchanged, not-live look puts it live under its stored name.
