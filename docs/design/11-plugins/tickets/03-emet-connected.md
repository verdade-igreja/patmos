# 03 Emet: the connected card and the service list

Status: open
Blocked by: 02
Design: ../reference/plugins-emet-<lang>-<h>.png, ../reference/plugins-emet-empty-<lang>-<h>.png, ../notes.md#connected-emet--working--done--offline--empty

## What

Draft: `emet_connected` and `service_row` in `view/settings_design.rs`.

- **Summary card** (`patmos_kit::Card`), `SUMMARY_H` 64: CheckCircle in `status.good`, "Conectado a
  <igreja>", "<host> · O Patmos só lê do Emet.", Outline **Desconectar** `DISCONNECT_W` 132.
  Desconectar deletes the key from the token store and the church from the library, and shows the
  Not connected page with the address kept. The key is never shown.
- **Próximos cultos**: caption heading, then a list that reserves `SERVICE_ROWS` (6) rows of
  `SERVICE_H` with `space::XS` gaps; more scroll inside it. Row: name left, "próximo" pill
  (`PILL_W` 64 × `PILL_H` 18) on the next service, date right in `WHEN_W` 180 formatted
  "dom 20 dez · 19:00" in local time (`when_label` gets a short weekday and month). Chosen:
  `accent.wash` fill and accent border. The next service is chosen on open.
- Empty: "Nenhum culto nas próximas semanas no Emet." in muted body on the first row.
- `EmetIn` loses `token` and `church_id`, gains the church name, host, and per service a name,
  a when label and a next flag.

## Done when

- Behaviour: tests that Desconectar clears the store and the church; that the next service is
  chosen on open; that the list's height is the same with 0, 4 and 9 services.
- Fit: 1280×680 and 960×510, both languages; a long service name ellipsizes before the pill.
- Look: the two references against `plugins-built`. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation
