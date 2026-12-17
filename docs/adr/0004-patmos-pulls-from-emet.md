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
   address, with a token and the church id. It writes nothing to Emet today; the one write it
   may use later is below.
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
- Patmos now holds an Emet token, so where it keeps it matters (see below).

## The one write: a lyric back to Emet

Amended 2026-12-17. Emet also offers `PUT /api/patmos/lyrics`, so a lyric fixed in Patmos can later
flow back to Emet. Patmos does not call it yet. Emet guards it as it guards its own web app: the
token's person must be allowed to edit that service's list, and a list is locked once its service
has started. Because of that guard, the token on the shared computer should belong to a person
who may already edit those lists, and no more. Any other write to Emet needs a new decision.

## Where the token is kept

Decided 2026-12-17. The token is not in the library database. The projection computer is shared
and volunteers do not type a system password, so the place must open without a prompt:

- Windows: Credential Manager, as a generic credential for this user on this computer.
- macOS and Linux: `emet-token` beside the library, readable by this user only (mode 0600). The
  macOS builds are unsigned, and the Keychain would ask for the login password after every update.
  Once builds carry a stable Developer ID signature, the Keychain can replace the file.

A token an older Patmos left in the database (`emet_token`) moves on the next start; the database
value is blanked only after the move succeeds.
