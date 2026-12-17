# ADR 0001: integrations use a local API and internal crates, not loadable plugins

Status: accepted, 2026-11-29. For Emet, replaced by
[ADR 0004](0004-patmos-pulls-from-emet.md): Patmos calls Emet.

## Context

OBS, emet and the backdrop were proposed as Patmos "plugins". They need different things:

- OBS and emet only need to know what is live, or to send and receive event data. They can run
  beside Patmos.
- The backdrop draws every frame into the output's `wgpu` render pass, behind the text.

Run-time-loaded Rust plugins (`.dll`/`.so`) have no stable ABI: every plugin must be built with
the exact same compiler and dependency versions as Patmos (egui and wgpu change often), and a
faulty plugin brings the projector down during a service. WASM plugins (wasmtime, Extism) are
stable but cannot draw in the render pass at the speed the backdrop needs.

## Decision

1. **Local API** for anything that can run outside the output loop. The remote server
   (`crates/patmos-remote`: HTTP, SSE event stream, commands, tokens) is that API. It gets a
   version (`/api/v1/...` aliases, `GET /api/version`), and tokens get **scopes** (`control` for
   phones, `read` for OBS pages). External integrations (OBS pages, an emet bridge, Stream Deck /
   Companion) are clients of it.
2. **Internal crates behind a trait** for anything that must run inside the frame loop or needs the
   rendered output: `patmos-obs` (obs-websocket client), `patmos-omt` (OMT sender), the backdrop
   later. Each is optional at build time (cargo feature) when it pulls a native library.
3. No run-time plugin loading. If third parties ever need in-process extensions, WASM on top of
   the same API is the first option to evaluate.

## Consequences

- Every new integration either uses the API (no Patmos release needed for changes on its side) or
  is a reviewed crate in this workspace.
- The API's JSON (`RemoteState` and commands) becomes a contract: changes are additive, and a
  breaking change needs a new version.
