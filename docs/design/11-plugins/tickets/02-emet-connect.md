# 02 Emet: connect with an address and a key

Status: open
Blocked by: 01; Emet's `GET /api/patmos/whoami` (AUTH-13 in the Emet song-library plan)
Design: ../reference/plugins-emet-new-<lang>-<h>.png, ../reference/plugins-emet-connecting-<lang>-<h>.png, ../reference/plugins-emet-refused-<lang>-<h>.png, ../notes.md#not-connected-emet-new-emet-connecting-emet-refused

## What

The Emet page while not connected. Draft: `emet_connect` in `view/settings_design.rs`. Real view:
the Emet arm of `view/settings.rs`; app side `app/emet.rs`, client `emet/client.rs`.

- A `FORM_W` (720) column: the intro sentence, **Endereço do Emet** with its help, **Chave de
  acesso** (password) with its help, the status line (`STATUS_H` 22, ticket 04 builds its kinds;
  here quiet and failed are enough), then blue **Conectar**, `CONNECT_W` 160.
- Remove the "Token" and "Igreja" fields and their i18n keys (`emet-token`, `emet-church`,
  `emet-missing`); add the new strings in both languages.
- Conectar: the client calls `GET /api/patmos/whoami` with the key and gets the church's id and
  name. Success stores the key in the token store (as today), the church id and name in the
  library, and shows the Connected page. A refusal shows "O Emet não aceitou esta chave. Peça uma
  nova a quem cuida do Emet." and keeps the key out of the store. The client sends the stored
  church id as `X-Church-Id` as today.
- An existing install (address, token and church id already stored) opens Connected without asking.

## Done when

- Behaviour: tests that Conectar is disabled without both fields and while connecting; that a
  whoami success stores the church and the key and a refusal stores neither; that an existing
  install opens Connected.
- Fit: 1280×680 and 960×510, both languages.
- Look: the three references above against `plugins-built`, both frames and languages. List every
  difference below.
- `scripts/check.sh` passes.

## Notes from implementation
