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
4. **Frames go to the same output texture `patmos-video` uses.** `libomt` decodes VMX1 itself and
   hands back UYVY, UYVA or BGRA (`OMTPreferredVideoFormat`). Patmos asks for `UYVYorBGRA`: UYVY is
   the fastest, and BGRA comes only when the frame has alpha. The output converts UYVY to RGB on
   the GPU. The receiver hands over one frame type, so the output draws a live source and a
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

## What `libomt.h` showed (2026-12-13)

Read from `openmediatransport/libomt`, `libomt.h` and README.

- Receive is plain C: `omt_discovery_getaddresses`, `omt_receive_create(address, frameTypes,
  format, flags)`, `omt_receive(instance, frameTypes, timeoutMs)`, `omt_receive_destroy`. An
  address is a discovered name or `omt://host:port`, which covers the typed fallback.
- `omt_receive` blocks up to the timeout and returns a frame whose memory is valid until the next
  call. No frame in the timeout means "sem sinal".
- Decoding happens inside `libomt`. On receive only UYVY, UYVA and BGRA come out, with audio as
  planar 32-bit float. Patmos never touches VMX1.
- `OMTReceiveFlags_Preview` asks for a 1/8th-size feed. It is a fit for the operator's preview
  without decoding full frames twice.
- `omt_receive_getvideostatistics` reports frames, dropped frames, bytes and codec time per frame.
  The latency-measuring ticket can use it instead of guessing.
- `omt_receive_setsuggestedquality` lets a receiver ask the sender for a quality. Senders on
  `Default` take the highest suggestion across receivers, so Patmos must not ask for `High` while
  the operator only needs a preview.
- Timestamps are 100 ns ticks and the sender stamps the original capture time. That is the basis for
  syncing audio later.
- `libomt` is .NET Native AOT, so running it needs no .NET. Only building it does (Linux scripts
  exist for x64 and arm64). Prebuilt Windows and macOS binaries are on the `libomtnet` releases
  page and ship with `libvmx`.
- The API is C with a global handle (`long long`), and `omt_receive` is not safe to call from two
  threads for the same frame type. One receive thread per instance fits decision 2.

## Open questions

- Should audio come later through Patmos, or stay in OBS for good?
- Does the output want a fixed resolution (scale the stream) or follow the stream's size?
- How much CPU does `libomt` decode take at 1080p60 on the church machines? Read `CodecTime` from
  the statistics in the first ticket.
