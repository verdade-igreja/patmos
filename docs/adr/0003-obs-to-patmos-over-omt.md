# ADR 0003: OBS content reaches the output over OMT, as a live source item

Status: proposed, 2026-12-13.

## Context

Patmos already sends to OBS: obs-websocket for video and scenes, Browser Sources for lyrics, and
OMT planned for the projector picture ([research](../research/obs-integration.md), ADR 0001).
The other direction does not exist: the operator cannot put what OBS produces (a camera, a
remote speaker, a graphic, a recorded segment) on the projector.

Options weighed:

| Option | Latency | Alpha | Audio | Cost |
|---|---|---|---|---|
| **OMT receive** | claimed under one frame; unmeasured | yes | yes, 32-ch float | new receiver; `libomt` |
| NDI receive | low (claimed) | yes | yes | proprietary SDK; GPL-3 conflict (research) |
| SRT into libmpv | 0.5 s to seconds | no | yes | almost free, but laggy |
| OBS Virtual Camera | low | no | no | same computer only; capture-device code |
| HDMI capture card | low | no | no | hardware |

## Decision

1. **OBS sends with the OMT plugin (`omtplugin`, OBS 31+). Patmos receives with `libomt`.** OMT
   is MIT, carries alpha, and is the same transport already chosen for Patmos → OBS, so one
   integration crate covers both directions.
2. **The receiver lives in `patmos-omt`** (the crate ADR 0001 names), behind a cargo feature.
   Without the feature, or without `libomt` on the machine, Patmos builds and runs as today and the
   feature is hidden in the UI. `libomt` is loaded at run time, so a missing library is a status
   message and never a failed start. It cannot stall the operator window: discovery and receive
   run on their own thread, like `patmos-obs`.
3. **A source is a new kind of item, "Fonte ao vivo" (live source).** The operator adds it to a
   roteiro like a video. Its content is a discovered OMT source name, not a file. Going live shows
   the newest frame on the output; leaving it returns to the background chain. A source that
   disappears shows the background, not a frozen frame or a black screen.
4. **Frames go through the path `patmos-video` already uses**: RGBA, uploaded to one output
   texture. The receiver hands over the same frame type, so the output draws a live source and a
   video identically, and encaixe (ADR 0002) applies to it.
5. **First version is video only.** The audio OMT carries is dropped. OBS keeps its own audio
   mix. Playing it through Patmos adds the drift problem the research warns about and needs a
   sync decision of its own.
6. **Alpha is accepted but not composited in the first version.** The frame is drawn opaque.
   Compositing over the background (a lower third from OBS over a Patmos background) is the
   follow-up that justifies picking OMT over SRT.
7. **The source is chosen by name, found by DNS-SD, with a typed `host:port` fallback** for
   networks that block multicast DNS.

Rejected: NDI receive, until the licence question in the research is settled. Rejected: SRT as the
main path, because its latency is wrong for a person speaking. SRT may still be worth a separate
"URL" item later; it would not need this crate.

## Consequences

- A 1080p60 OMT stream is about 86–260 Mbps (research figure). The two machines need wired
  gigabit. Wi-Fi is not supported; the settings panel says so.
- `libomt` ships prebuilt for Windows and macOS. Linux builds it from source and needs .NET 8, so
  Linux is the last platform and not part of the first release.
- The OMT ecosystem is small (research). If the plugin or `libomt` stops being maintained, the
  frame type in decision 4 lets another receiver (NDI, SRT) replace it without touching the
  output.
- Operator window needs a source picker, a connection status ("sem sinal" when no frames arrive
  for about a second) and a preview of the live source before it goes out.
- Latency and CPU of the receive path are unmeasured. The first ticket must measure them on the
  real church machines before the item is built.

## Open questions

- Does `libomt` expose a receive call that returns decoded frames, or compressed VMX that Patmos
  must decode? This decides how much CPU the output machine needs. Check the C API before ticketing.
- Should audio come later through Patmos, or stay in OBS for good?
- Does the output want a fixed resolution (scale the stream) or follow the stream's size?
