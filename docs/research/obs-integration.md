# Research: sending lyrics, media and the projector output to OBS

2026-11-29. Question: OBS streams to YouTube on another computer on the same LAN. How do
projection apps send it the lyrics (as a lower third), videos with sound, images and slides, and
what should Patmos do? Sources checked on that date.

## What other apps do

- **ProPresenter 7**: an NDI screen with alpha (premultiplied or straight, since 7.14); "Looks"
  give the stream its own lower-third theme while the projector keeps the full look.
  <https://support.renewedvision.com/hc/en-us/articles/18438961234835-Premultiplied-and-Straight-Keying>.
  Churches report NDI audio drifting in OBS: <https://obsproject.com/forum/threads/slide-delay-on-obs.151856>.
- **FreeShow**: any output can enable NDI with "Transparent"; each output has its own style. Not on
  Linux. <https://freeshow.app/docs/ndi>, <https://freeshow.app/docs/outputs>.
- **Holyrics**: built-in web server; LAN URLs used as OBS Browser Sources with a transparent
  background. IP changes break the URL (hence the "Holyrics Finder" OBS plugin).
  <https://obsproject.com/forum/resources/holyrics-finder.2325/>, <https://github.com/holyrics/API-Server>.
- **OpenLP**: Browser Source on a stage view (`http://IP:4316/stage/stream`), websocket on 4317.
  No NDI. <https://obsproject.com/forum/resources/obs-openlp-lyrics-interface.987>.
- **EasyWorship 7**: NDI "Alternate Output" with a lower-third theme.
  <https://support.easyworship.com/support/discussions/topics/24000021276>.
- Common practice: NDI with alpha in the commercial apps, Browser Source in the free ones; window
  capture plus chroma key is still common.

## Transports

| Option | Carries | Alpha | Licence | Notes |
|---|---|---|---|---|
| Browser Source + LAN HTTP/SSE | text, images, (muted) video | yes (CSS) | none needed | Built into OBS. <https://obsproject.com/kb/browser-source.html> |
| obs-websocket v5 | commands: text, media play/stop/seek, scene switch | n/a | GPL-2, built into OBS | `SetInputSettings`, `TriggerMediaInputAction`, `SetCurrentProgramScene`. Rust: `obws` 0.15. <https://github.com/obsproject/obs-websocket/blob/release/5.0.0/docs/generated/protocol.md> |
| OBS Media Source on an HTTP URL | a whole video file, with sound, decoded by OBS | no | none | Full quality, clean audio straight into the OBS mix |
| **OMT** (Open Media Transport) | video + 32-ch float audio | yes (BGRA/UYVA/PA16) | MIT | VMX codec, ~86–260 Mbps 1080p60, DNS-SD discovery. C API `libomt` (prebuilt Windows/macOS; Linux builds from source with .NET 8). OBS `omtplugin` v1.0.0.19, OBS 31+. Small ecosystem. <https://github.com/openmediatransport> |
| NDI 6.4 | video + audio | yes (BGRA/UYVA) | proprietary SDK, royalty-free | Best ecosystem (DistroAV 6.2.2, OBS 31.1.1+). SDK licence §3d requires the product's licence to forbid modifying the NDI parts: conflicts with GPL-3 unless a §7 exception is added (NyxMap did, unconfirmed by Vizrt). Load the user-installed runtime dynamically (`grafton-ndi` 3.0). <https://docs.ndi.video/all/developing-with-ndi/sdk/licensing> |
| SRT/UDP into a Media Source | video + audio | no | open | 0.5 s to seconds of latency. |
| HDMI/SDI capture card | the projector picture | only with key/fill | n/a | Hardware fallback. |

## Video messages

Sending a video over a network transport puts its sound through the same A/V drift problem
(churches add ~400 ms offsets). The cleaner way: OBS plays its own copy of the file, started by
Patmos through obs-websocket, with the file served by Patmos over HTTP so no folder sync is
needed. Start skew between the two machines is a few tens of ms (estimate, not measured).

## Decision

See `docs/adr/0001-local-api-instead-of-plugins.md`: Browser Source
pages for lyrics and media, obs-websocket for videos and scenes, and OMT for the projector
picture. NDI is left for later because of the GPL question.
