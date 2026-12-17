# ADR 0004: Patmos connects to Emet, not Emet to Patmos

Status: accepted, 2026-12-17. Replaces the "emet bridge" line of
[ADR 0001](0001-local-api-instead-of-plugins.md) for Emet only.

## Context

ADR 0001 made every outside integration a client of Patmos's local API, and listed an "emet
bridge" among them: Emet would reach into Patmos to send lyrics and a service's files.

Emet is a web service; Patmos runs on the church's projection computer, usually behind the
church's router with no fixed address. For Emet to reach Patmos, the church would have to open a
port or run a tunnel, and the local API would have to accept writes from outside the building.
What Patmos needs from Emet is small and read only: the song lyrics, the next services and their
songs, and the screen files prepared for a service.

## Decision

1. Patmos calls Emet. The `emet` module sends GET only, to `/api/patmos/...` on the church's Emet
   address, with a token and the church id. It writes nothing to Emet.
2. The token goes only over https, or over plain http to this computer (for local testing).
3. Downloads run on the background worker, one song or one file at a time, so the projector keeps
   drawing and a refusal partway keeps what already landed.
4. The local API stays the way in for clients that run beside Patmos (OBS pages, phones,
   Companion). Emet is not one of them.

## Consequences

- Nothing on the church network has to be opened for Emet.
- Emet changes reach Patmos only when the operator downloads; there is no push. A lyric Emet has
  changed replaces the Original version; versions the operator made stay.
- `/api/patmos/...` on Emet becomes a contract Patmos depends on: changes there are additive.
- Patmos now holds an Emet token, so where it keeps it matters (see the open question below).

## Open question

The token is kept in plain text in the library database (`emet_token`). Moving it to the
system's credential store is proposed and not yet decided.
