# 05 Diagnóstico goes

Status: open
Design: owner, 2026-12-18: "I don't know what Diagnóstico is for, never used it."

## What

Diagnóstico shows frame timings and the log file path. Volunteers do not need it.

- Remove the Diagnóstico row from Configurações (`view/settings.rs`, `Topic::Diagnostics`), the
  "floating-diagnostics" entry from the top bar's Configurações menu (`SETTINGS_ENTRIES` in
  `view/top_bar.rs`) and from `view/floating.rs`, and its design states.
- Keep the one useful part: at the bottom of the **Atualizações** page, a small Ghost button
  **Abrir arquivo de registro** (en "Open log file") that reveals the log file (the action the
  Diagnóstico page uses today), with the caption "Para enviar a quem ajuda com um problema."
  (en "To send to whoever helps with a problem."). The timings display goes.
- Remove the unused code and i18n keys in both catalogs (`settings-diag-timing`, …).

## Done when

- Tests: the settings list and the menu no longer have Diagnóstico; the Atualizações page has the
  log button and it fires the reveal intent; no dead `Topic::Diagnostics`.
- Look: Atualizações page screenshot, both languages.
- `scripts/check.sh` passes.

## Notes from implementation
