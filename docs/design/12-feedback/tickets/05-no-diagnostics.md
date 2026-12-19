# 05 Diagnóstico goes

Status: done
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

- Built by Claude (Grok's weekly limit was reached).
- Gone: `Topic::Diagnostics`, `Row::Diagnostics`, `SettingsPage::Diagnostics`/`DiagIn`, the
  "Teste de carga" switch (`Intent::Stress`, `PatmosApp.stress`), the timing text helpers in
  `app/mod.rs`, the "diagnostics" design state and wireframe row, and the keys
  `floating-diagnostics`, `settings-diag-*`, `stress`, `status-key-to-paint*`, `status-frames*`
  and `status-line` in both catalogs (with the i18n asserts that only checked them). The frame
  stats in `Shared` stay.
- Atualizações: a third card with a full-width Ghost **Abrir arquivo de registro** and the muted
  caption under it, shown only when there is a log file (`UpdatesIn.has_log`). It sends
  `Intent::RevealLog`, which opens Finder or Explorer on the log via `reveal::show_in_folder`.
- A window saved with Diagnóstico open reopens with nothing in the centre (the old key no longer
  parses).
- Tests: the page reveals the log only when there is one (view and app); the settings list ends
  at Atualizações; the menu and the Topic lists no longer have Diagnóstico.
