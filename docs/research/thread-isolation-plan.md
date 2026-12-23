# Patmos thread isolation: audit and plan

Audit date: 2026-12-21. Read-only audit of main at 26cc113, plus the uncommitted
`patmos-wt/video-thread` worktree. Nothing was built or run.

## Status (updated 2026-12-22)

Read this first if you pick the work up on another machine.

- **Phase A is done.** All but A3 was merged to main as 44a8033.
  - A9, the video sink, merged earlier as 3da883e.
  - A1, A5, A7, A6, A4 and A8 were built as written below. A4's writer thread is
    `patmos-db-writer` in `app/db_writer.rs`. Tests call `app.flush_writes()`
    after `persist_ui()`.
  - **A2 took a lighter route than written.** There is no `patmos-fit` worker
    and no size quantising. `fitted_font_size` (output.rs) measures the text
    once at the template's base size and scales the result. `settle_fit` then
    lays it out at the found size and steps down by 2 % until it fits. Each
    slide now costs 2–3 layouts instead of about 13. Sizes match the old
    search, or come out at most 1.6 % smaller (test
    `the_scaled_fit_matches_a_full_search_and_fits`). The fit cache key holds
    the `Template` itself, so `template::write` no longer runs per paint.
  - **A3 is done** (shadow approved by the owner on 2026-12-22, pictures in
    docs/design/08-text-look/shadow/). A soft shadow is 9 copies instead of 25.
    `app/atlas.rs` logs each window's atlas and warms the letters of the
    selected modelo at the output's size. The projector's thread does it only
    under a still picture that has had no wake for 250 ms, so never with the
    fundo animado or a video playing behind the text. No larger
    `max_texture_side` and no render-to-texture.
- **Not tested yet:** the original freeze on a real Windows PC.
- **Section 6** (budget logs, spans, the no-blocking-work guards, the frame-cost
  test) is not built yet. Its points 1–3 are the way to measure Phase B.
- **Phase B: B1 to B5 are built.** B3 to B5 are proven on Linux only.
  - **B1:** `app/output_frame.rs`. The operator window publishes an immutable
    `OutputFrame` through an `ArcSwap`, only when something in it changed, and
    wakes the output. The output viewport reads no `Shared` field and no
    library. It still writes to `Shared`: the commands of its own keys (it then
    publishes the result itself, so a key works while the operator window is
    minimized) and one report per pass (paint time, size, frame stats, the
    change it painted). B3 has to carry those two over.
  - **B2:** the fades were already time-driven (`Fade` holds start and
    duration, and the blend is computed at paint time), so nothing was
    rewritten there. A test now holds it. Two leftovers after the end of a fade
    were fixed: the previous background in the bars of a letterboxed one, and
    the texture of a video that was left. While such a fade runs, the previous
    background still shows in the bars and goes at its end, without a dissolve.
  - **B3, B4, B5:** the projector is a winit window of its own, painted by the
    `patmos-projector` thread (`app/projector.rs`, `app/projector/render.rs`)
    on eframe's GPU device. There was no separate trial: it went straight into
    the app. It is the default on every system. `PATMOS_OUTPUT=viewport` gives
    the old deferred viewport, kept for one release; three failures in a row
    switch to it by themselves.
  - **Section 6 point 6 is met on Linux.** `PATMOS_STALL_TEST=1` stops the
    operator 300 ms, ten times. Longest output gap during the stops, on a
    60 Hz virtual second screen: 26 ms with the fundo animado and 36 ms with a
    30 fps video background. The old path gives about 319 ms.
  - **One device, many threads:** wgpu fails to configure a surface while
    another thread submits, and that ended the app when a window was resized
    (on the old path too, less often). `gpu_gate.rs` holds the others off. A
    new thread that submits work must take `gpu_gate::submitting()`.
  - **Not proven:** macOS, Windows, a real second screen, a real change of
    display scale, unplugging the projector. Steps, risks and what to send
    back: `docs/research/projector-thread-check.md`.
  - **Not tested:** B1 and B2 on Windows, on macOS, and on a real second
    screen.
- **Working rules:**
  - One worktree and branch per step, merged into a phase branch.
  - Run `scripts/check.sh` before each commit.
  - When the phase is done, merge it to main and push. No release and no tag.
  - Never run two `cargo test` or `check.sh` runs at once on one machine,
    because they hang each other.

## 0. The one-paragraph answer

The projector window is an egui *deferred viewport*. eframe runs it on the same
thread as the operator window, one after the other: operator `ui()`, operator
tessellate + texture upload + present, output callback, output tessellate +
upload + present. The output can only paint as often as that whole loop
completes. So every millisecond the operator UI spends anywhere (SQLite, file
stats, font fitting, image premultiply, thread joins) is a millisecond the
projector freezes. The owner's requirement ("the presentation screen isolated,
nothing competes with it") cannot be fully met while the output is an egui
viewport of the same eframe app. The plan is two-stage:

1. **Phase A (days, low risk):** make the shared UI thread do only bounded,
   cheap work per frame. Move every DB access, file stat, decode, premultiply,
   font fit and player teardown off it. This removes the slide-change hitch on
   its own in all likelihood, and is needed by any later architecture anyway.
2. **Phase B (weeks, medium-high risk):** give the projector its own render
   thread: own wgpu surface, own `egui_wgpu::Renderer`, own `egui::Context`
   (own font atlas), reading an immutable snapshot of the output state. The
   winit window stays on the main thread (macOS rule), only rendering and
   present move. Then a slow operator frame can no longer freeze the projector.

A separate output process (option c) gives the strongest isolation but costs
far more (IPC, duplicated video stack, window/fullscreen management twice) and
is kept as a fallback only.

---

## 1. Inventory: work on the UI thread

All in `crates/patmos/src/app/` unless noted. "Every frame" means every
operator repaint; during video or fades the operator repaints at display rate.

### 1.1 `PatmosApp::ui` (mod.rs:732-937), in order

| # | Where | What | Nature | Per frame? |
|---|---|---|---|---|
| 1 | mod.rs:738 `poll_file_dialog` | channel poll | cheap | yes |
| 2 | `flush_pending_deck_append`, `backdrop.poll_export` | channel polls | cheap | yes |
| 3 | sidebar/media.rs:231 `pump_thumbs` | for **every media without a texture**: `lock_library` + `thumb_source` (video: `thumbnail_path` + `Path::is_file()` stat); receives decoded thumbs, `ColorImage::from_rgba_unmultiplied` + `load_texture` (160 px, cheap) | **blocking IO (stat) + lock**, N per frame | yes |
| 4 | background.rs:296 `pump_backgrounds` | receives decoded backgrounds (up to 3840x2160, src/background.rs:17-20) and does `from_rgba_unmultiplied` (per-pixel premultiply of up to 33 MB) + `load_texture` on the UI thread | **CPU 10-40 ms burst** | on arrival |
| 5 | updates.rs:223 `pump_updates` | channel; `install` on download | cheap (install rare) | yes |
| 6 | emet.rs:463 `pump_emet` | channel; `save_settings`, `keep_services` (DB) on messages | DB on arrival | rare |
| 7 | mod.rs:753 / 882 `sync_templates` (2214) | `sync_line_counts` (auto_mode.rs:286, `prune_song` DB read when max lines change), `rebuild_live` | DB on change | yes (cheap unless change) |
| 8 | auto_mode.rs:154 `refresh_timings` | 2 SQLite reads (`read_timing` 380 -> patmos-library timing.rs:22: scope query + SELECT + JSON parse) | **DB, unconditional** | **twice per frame** (mod.rs:754 and ~885) |
| 9 | remote_panel.rs:535/552 `boot_remote`, `drain_remote_commands` | channel + apply_command | cheap | yes |
| 10 | background.rs `sync_background` (757, 883), `request_backgrounds` (332, twice) | `active_media_ids` (2x `with_shared`), `background_decode_path` for videos: `lock_library` + `thumbnail_path` + `is_file()` stat **every frame until decoded** | lock + stat | yes |
| 11 | key handling | `apply_command` per key | cheap-ish | on input |
| 12 | `new_frame` (~940-1237) | the whole operator UI build; see 1.3 for per-page costs | CPU | yes |
| 13 | `persist_ui` (end of new_frame; ui_state.rs:169-301) | ~20 `serde_json` serialisations (incl. draft song / announcement), `lock_library`, `set_setting` for changed keys; KEY_OPEN includes the preview slide row -> **a DB write each time the preview moves** | CPU + lock + DB write | yes |
| 14 | `drive_recording`, `drive_auto`, `drive_section_autoplay` | timers; DB on recording save | cheap | yes |
| 15 | videos.rs:249+ `pump_videos` | see 1.4 | **stat for every video media, DB writes, thread joins, 1080p upload** | yes |
| 16 | live_video.rs `pump_live_video` | upload_live_frame 662-696 (premultiply + `texture.set`), drops | CPU 4-5 ms/frame | yes when playing |
| 17 | mod.rs:910 `show_viewport_deferred` | builds `background_snapshot()` (background.rs:159-210: clones every decoded texture handle, media fit, item) and `templates.snapshot()` every frame | allocation | yes |
| 18 | `watch_output` | output_watch.rs | cheap | yes |
| 19 | mod.rs ~1813-1826 `persist()` when `state_dirty` | `save_state` (patmos-library lib.rs:1728, INSERT .. ON CONFLICT) under `lock_library` | **DB write on every slide change** | per slide change |
| 20 | remote_panel.rs:564 `sync_remote` | `remote_stamp` (1123) clones items + playback rows every frame; `flush_remote` (821) / `build_remote_state` (845) on change; serialisation is on `patmos-remote-events` | allocation | yes |
| 21 | `wake_file_dialog` | cheap | | yes |

### 1.2 Output viewport paint (mod.rs:2347-2487), runs on the same thread

- `take_commands` / `apply_command`; `with_shared` clone of fade state and of
  the `video_frames` HashMap.
- Test pattern: `monitors::screens()` (cached under a mutex, cheap).
- `paint_fade` via `backdrop::paint_with` (backdrop.rs:946; the shader draw is
  a wgpu `CallbackTrait`, prepare/paint at 887-926, GPU-side, cheap on CPU).
- output.rs:501 `paint_slide` -> 569 `fitted_font_size`, keyed by `FitKey`
  { text, **`template::write(template)` string serialised on every paint**,
  output size, ppp }; LRU `fit_cache` (Mutex<Vec>, 128 entries, 760-780).
  On a miss, `fit_font_size` (patmos-core/src/text_layout.rs:69) does a base
  layout plus up to 12 binary-search `layout_job` calls, each at a new size.
  In epaint 0.38 layout rasterises glyphs into the shared font atlas at layout
  time (text_layout.rs:374/424 -> fonts.rs:743 `allocate_glyph`), so a miss
  rasterises the slide's glyphs at ~13 sizes, at 80-100 px for 1080p.
- Shadow: 25 galley copies (5x5 Gaussian, output.rs:697-723) + 8 outline copies
  + fill = up to 34 text shapes per leg, both legs during a fade: heavy
  tessellation every fade frame.
- `paint_announcements` lays text out every frame (output.rs:379, 405).
- Then `with_shared` again to record `output_painted_at`, `note_output_gap`,
  stats, the key-to-paint log; `request_repaint` for itself and ROOT.

### 1.3 Slide change: why it hitches

One slide change triggers, all on the one thread:

1. Output: 2 fit misses during the fade (new text), 34 shapes x 2 legs.
2. Operator live monitor (right_column.rs `paint_live_at` -> `paint_fade` at
   its own size -> **different FitKey** -> its own ~13 layouts).
3. Song preview main + previous + next (song_centre.rs ~330-343,
   `paint_slide_at`) -> up to 3 more fits at other sizes.
4. Template editor previews / song page when open.
5. `persist()` SQLite write (`state_dirty`), `persist_ui` write (preview row).
6. If the next item has a different background: a `Video` is dropped inside
   `players.retain(...)` (videos.rs) at the end of the fade -> `Drop for Video`
   (patmos-video player.rs ~229-262) **joins the render and event threads and
   calls `mpv_terminate_destroy` synchronously** - tens to hundreds of ms on
   Windows.
7. Font atlas: every new size adds glyphs; epaint `Fonts::begin_pass`
   (fonts.rs:177-184) **clears the whole atlas and every galley cache when fill
   passes 80 %**, so every visible text in both windows is re-rasterised the
   next frame and the whole atlas texture is re-uploaded. The atlas is shared by
   both viewports. This is the most likely cause of the *occasional* big spike
   that does not repeat on every slide.

So 4-5 fits x ~13 layouts at large sizes + DB writes + possible thread join, on
the thread the projector waits for. On Windows (slower font rasteriser, slower
fs, antivirus on every stat, DXGI present) the measured Mac 9-13 ms becomes a
visible freeze.

### 1.4 Video pumps (videos.rs, live_video.rs)

- videos.rs:160-191 `enqueue_probes`: **every frame**, for **every video media**:
  `lock_library` + `thumbnail_path` + `is_file()` stat.
- `poll_probes`: `set_media_details` DB write on UI thread.
- `players.retain(...)` / `poll_opens`: drops `Video` on the UI thread (joins).
- Per frame: `take_frame` + `upload_frame` (`from_rgba_unmultiplied` +
  `texture.set` of ~1080p RGBA = the measured 4-5 ms/frame). `MAX_RENDER` 1920x1080.
- live_video.rs: open on a thread (241, good); `fade_out` spawns a thread (good)
  but **drops a `Video` synchronously when a fade is already running**
  (214-218); stale results dropped in `poll` (270); parked drop (501);
  `set_video_end` / `set_video_volume` DB writes (984, 1115).

### 1.5 Per-page builders (only while that page is open)

- library_panel.rs:224 `library_data`: O(songs x items) filter every frame.
- run_setup.rs:430 `setup_page`: `run_templates()` + `events()` **DB reads every
  frame** while the Event sheet is open.
- 241 `lock_library` call sites in the app (library_panel 33, song_editor 24,
  mod 18, song_detail 14, remote_panel 12, text_models 10, run_column 10,
  announce 10, ...). Most are on intent, but several are in per-frame paths
  listed above.

---

## 2. What is already threaded, and the locks that can still stall the UI

Threads that exist today:

| Thread | Where | Notes |
|---|---|---|
| `patmos-thumbs` | media.rs ThumbnailPump | decodes; UI uploads (small) |
| `patmos-backgrounds` | src/background.rs BackgroundPump | decodes; **UI premultiplies + uploads full size** |
| `patmos-video-open`, `patmos-video-probe` | videos.rs | open/probe off thread; drops are not |
| mpv render + event threads per `Video` | patmos-video player.rs | commands via channel + `mpv_wakeup`, non-blocking |
| live video open / fade-out | live_video.rs:241, 214 | partly |
| `patmos-remote-accept`, `patmos-remote-events`, one thread per request | patmos-remote server.rs | |
| `patmos-backdrop-export`, `patmos-backdrop-stills` | backdrop.rs:589, 710 | |
| updates check/download | updates.rs:124, 142 | |
| Emet client jobs | emet.rs:196, emet/client.rs:300 | |
| file dialog | file_dialog.rs:243 | |
| audio device list | sound.rs:174 | |
| background preview | backgrounds_panel.rs:496 | |
| OBS client | patmos-obs client.rs:125 | |
| backdrop export encoder | patmos-backdrop export.rs:112 | |

Locks the UI thread can block on:

1. **`Arc<Mutex<Library>>` (lock_library, mod.rs:2546).** One SQLite connection
   with `locking_mode=EXCLUSIVE`, `busy_timeout=0`, WAL, `synchronous=NORMAL`
   (patmos-library lib.rs:2041-2054). Holders off the UI thread:
   - remote request threads: `OperatorHost::authenticate` (remote_panel.rs
     139-160) locks and does a `touch_remote` **UPDATE on every request and SSE
     re-auth**; `media_file` (162); `songs` (183) runs `summaries()` under the
     lock; pairing `add_remote`.
   - Emet jobs: `sync_lyrics` (emet/mod.rs:84-100) locks per song, `MediaStore`
     stores downloaded files (lock per file, may include the copy).
   - Imports and thumbnail jobs that touch the library.
   Any of these holding the lock while the UI's per-frame `refresh_timings`,
   `pump_thumbs`, `enqueue_probes` or `persist_ui` wants it = UI stall =
   projector freeze. A phone on the remote causes a write per request.
2. **`Arc<Mutex<Shared>>` (with_shared).** Short critical sections; the remote
   and output paths take it several times per frame. Low risk today, but it is a
   coupling point for Phase B.
3. **`fit_cache` mutex** (output.rs:760-780): UI-only today, fine.
4. **Thread joins on the UI thread:** `Drop for Video` (above);
   `RemoteServer::shutdown` (patmos-remote server.rs ~237-262) joins
   accept/event/worker threads with a 200 ms `recv_timeout` and
   `wait_until_closed` -> **turning the remote off can freeze the projector
   ~200 ms+**.

---

## 3. In-progress fixes (video-thread worktree) - kept separate

These are not part of this plan, but the plan assumes them:

- **GPU frame sink** (`crates/patmos/src/app/video_texture.rs`, `FrameSink`
  trait in patmos-video lib.rs, `Video::open_into`): mpv's render thread forces
  alpha to 255 (`Scratch::opaque_rows`) and calls `Sink::frame`, which creates
  an `Rgba8Unorm` wgpu texture per size and does `queue.write_texture` +
  `queue.submit([])`. The UI only registers the wgpu texture once per size with
  `renderer.write().update_egui_texture_from_wgpu_texture`. Removes the 4-5 ms
  per-frame upload from the UI. Review notes:
  - wgpu `Queue` is Send+Sync and submission order is serialised, so writes from
    the render thread are safe; the UI samples whatever was last submitted
    (no tearing within a frame, but no frame pacing either).
  - The per-size `renderer.write()` takes eframe's renderer RwLock on the UI
    thread; fine once per size, must never be per frame.
  - Check colour space: `Rgba8Unorm` sampled by egui's shader that expects
    gamma-space unorm is correct; `Rgba8UnormSrgb` would double-convert.
  - `opaque_rows` touches every pixel on the render thread (cheap there, and off
    the UI thread, so fine).
  - With the sink, the remaining per-frame UI work for video is just a texture
    id lookup. Good, and it is also the right shape for Phase B (the output
    render thread can sample the same wgpu texture; same device).
- **Premultiplied upload** (`from_rgba_premultiplied` fallback): yes, and extend
  it to backgrounds (A3 below).
- **hwdec copy-back**: orthogonal (render-thread cost).
- **Profiling slide-change frames**: should use the spans from section 6.

---

## 4. Architectural options

### (a) Keep egui as is, make per-frame work tiny and bounded

- What: Phase A below. Rule: `ui()` and the output callback do no IO, no DB, no
  `fs` call, no join, no image conversion, no unbounded layout; heavy results
  arrive through channels and are applied in O(1).
- Gain: removes all known stall sources; the operator frame should drop to a few
  ms. Fixes the reported symptom with high probability.
- Limits: the output still shares the thread with the operator UI. Any future
  regression, any long egui layout (big library list, big song editor), any
  `present` that waits on vsync of the *other* window, and the shared font atlas
  clear still couple them. It does not meet the owner's requirement *as a
  guarantee*, only in practice.
- Note on present: eframe presents each viewport in turn with `AutoVsync`
  (egui-wgpu lib.rs:86, `desired_maximum_frame_latency` 2). On Windows with two
  monitors at different refresh rates, a blocking present of one window delays
  the other. Worth measuring (time around `present`); eframe does not expose
  per-viewport present modes.
- Cost: low-medium (a series of small PRs). Risk: low.

### (b) Dedicated render thread for the output

- What: the projector window is a raw winit window created by the app (on the
  main thread, via eframe's event loop or a sibling `winit` window created in
  `App::raw_window_event`/creation context). A dedicated thread owns its
  `wgpu::Surface`, an `egui_wgpu::Renderer` and its **own `egui::Context`**
  (own font atlas: no atlas sharing, no shared clears). It loops at the output
  monitor's vsync, reads an immutable `Arc<OutputFrame>` snapshot (slide text,
  template, fade progress/start time, background ids, backdrop recipe,
  announcements) published by the UI thread through an `ArcSwap`/triple buffer,
  and paints with the existing `output.rs` paint code (it is already a function
  of state + painter).
- Platform constraints:
  - macOS: winit windows must be created and their events pumped on the main
    thread, but a `CAMetalLayer` can be rendered to and presented from another
    thread; `wgpu::Surface` is Send+Sync. Resizing must be coordinated (the
    render thread reconfigures the surface when it sees a new size from the
    main thread).
  - Windows: DXGI swapchain present from a non-UI thread is fine. The HWND's
    message pump stays on the main thread. Fullscreen/borderless and monitor
    placement stay on the main thread (as now).
  - Same `wgpu::Device`/`Queue` as eframe (from `RenderState`) so video
    textures from the frame sink and backdrop pipelines are shared directly.
- What moves out: fades are time-based on the render thread (start time +
  duration), so they continue smoothly even if the operator stalls; video frames
  come straight from mpv's sink; the backdrop shader draws there.
- Input on the projector window (F-keys, Esc): the main thread forwards winit
  events into the app's command channel (as the deferred viewport does now via
  `take_commands`).
- Cost: high (2-4 weeks): window lifecycle, fullscreen/monitor switching, DPI,
  test pattern, screenshots (`shots`) and kittest coverage of the output, the
  operator live monitor must render the same picture (keep it as an egui paint
  in the operator; or later show the output via a shared texture).
- Risk: medium-high (eframe does not officially support a foreign window in its
  loop; must use winit directly via `eframe::CreationContext` / raw handles, or
  move to `egui-winit` + `egui-wgpu` without eframe). Gain: true isolation of
  the projector from the UI, previews and all other work: exactly the owner's
  requirement.

### (c) Separate output process

- What: a `patmos-output` process owns the projector window, mpv players for
  backgrounds/live video, the backdrop shader; the operator sends state over
  IPC (local socket, serde) and media paths.
- Gain: strongest isolation (a crash or GC-like stall in the operator cannot
  touch the output; the OS schedules it independently).
- Cost: very high: IPC protocol and versioning, two windows managed across
  processes (focus, fullscreen, monitor choice), video stack duplicated (the
  operator live monitor needs its own preview of the video or a shared-texture
  path - IOSurface on macOS, DXGI shared handles on Windows), packaging and
  updater changes, two processes to kill/restart. Risk: high.
- Verdict: fallback only, if (b) fails on a platform.

**Recommendation:** do (a) now, it is required groundwork for (b) anyway (the
output snapshot must not need the library or the UI). Then do (b) for the
projector. Previews, thumbnails, imports and APIs are already "own thread"
work once (a) is done; their remaining contact with the UI is a channel poll
and an O(1) texture swap.

---

## 5. Prioritised plan

Gains are expected effects on the slide-change frame and the per-frame floor;
measure each with section 6 before and after.

### Phase A: bounded UI frame

| Step | Change | Files | Gain | Risk |
|---|---|---|---|---|
| A1 | **Reap players off thread.** Never drop a `Video` on the UI thread: send it to a `patmos-video-reaper` thread (channel of `Video`). Covers `players.retain`, `poll_opens`, live_video.rs 214-218, 270, 501. Same for `RemoteServer::shutdown` (spawn the join). | app/videos.rs, app/live_video.rs, app/remote_panel.rs | removes 10-300 ms spikes at item/background change and remote off | low |
| A2 | **Fit text off the UI thread.** A `patmos-fit` worker with its own `epaint::Fonts` computes font sizes for every slide of a song (output size, live monitor size, preview sizes) when the song/template/size changes; UI and output only read the cached size (fallback: last size, or the base size for one frame). Cache the template key (hash once per template change, not `template::write` per paint). Quantise sizes (e.g. 2 px steps) so fewer glyph sizes enter the atlas. | output.rs (501-780), patmos-core text_layout.rs:69, right_column.rs, song_centre.rs | removes ~50-65 large layouts per slide change; slows atlas growth | medium (fit results must match what the UI lays out: same fonts, same ppp) |
| A3 | **Atlas hygiene.** Pre-warm the atlas with the output font at the quantised sizes when a template is applied; log `fonts.font_atlas_fill_ratio()` and atlas clears; consider a larger `max_texture_side`. Reduce the shadow to fewer samples (e.g. 9 instead of 25) or render text+shadow once to a texture per slide (render-to-texture on the GPU, then the fade only blends two textures). | output.rs:697-723, mod.rs | removes the periodic full-atlas spike; cuts fade tessellation from 68 to ~4 shapes | medium (visual match; compare reference PNGs per docs/design/plan.md) |
| A4 | **Library writer + read cache.** A `patmos-db` actor thread owns the `Library`; the UI sends writes (state, ui_state, timings, media details, settings) as coalesced messages and never waits; reads used per frame (`refresh_timings`, `prune_song`, `run_templates`, `events`, thumbnail paths) become cached values refreshed by messages on change. Start with the per-frame ones: `persist()`, `persist_ui`, `refresh_timings` (and call it once, on change), `setup_page`. | app/mod.rs, app/ui_state.rs, app/auto_mode.rs, app/run_setup.rs, patmos-library | removes DB from the frame; removes contention with remote/Emet | medium (ordering: a write then a read of the same row must see it; route both through the actor) |
| A5 | **No `fs` in the frame.** Cache thumbnail existence per media (set by the thumbnail/probe workers, invalidated on import); `enqueue_probes` only for media not yet probed, driven by an event, not per frame; same for `background_decode_path` and `pump_thumbs`. | app/videos.rs:160-191, app/sidebar/media.rs:231, app/background.rs | removes N stats + N locks per frame (big on Windows with antivirus) | low |
| A6 | **Premultiply on the workers.** Backgrounds and thumbs arrive premultiplied; UI uses `from_rgba_premultiplied` (no per-pixel pass). Better: upload on the worker via `queue.write_texture` into a wgpu texture (as the video sink does) and register it once. | src/background.rs, app/background.rs:296, media.rs | removes 10-40 ms burst per 4K background | low |
| A7 | **Remote without writes per request.** `touch_remote` at most once per N minutes per device (in-memory last-touched map); `songs` summaries served from a snapshot the UI publishes, not under the library lock. | app/remote_panel.rs:139-183 | removes lock contention from phones | low |
| A8 | **Stop per-frame cloning.** `background_snapshot`, `templates.snapshot`, `remote_stamp`: build once on change behind an `Arc` and hand the `Arc` out. | app/background.rs:159-210, app/remote_panel.rs:1123, mod.rs:910 | fewer allocations; also the snapshot shape Phase B needs | low |
| A9 | **Video sink merge** (in-progress branch). | video-thread worktree | removes 4-5 ms per video frame | in review |

Suggested order: A1, A5, A9, A6, A7 (all small, low risk), then A4, A2, A3,
A8. A1+A5+A4(persist, refresh_timings) are the cheapest likely wins for the
Windows freeze; A2+A3 are the likely root of the slide-change cost itself.

### Phase B: output render thread

| Step | Change |
|---|---|
| B1 | Define `OutputFrame` (immutable, `Arc`) = everything `output_viewport` reads today; UI publishes it via `ArcSwap` when state changes. Make `output_viewport` paint only from it (no `with_shared`, no library). Ships on its own, still inside the deferred viewport. |
| B2 | Make fades time-driven from the snapshot (start instant + duration), so a late frame shows the right blend, not a stalled one. |
| B3 | Spike: raw winit window for the projector + render thread with own `egui::Context`, `egui_wgpu::Renderer`, `wgpu::Surface`, sharing eframe's device. Prove on macOS and Windows: fullscreen on the chosen monitor, resize, DPI, present at the output's vsync, F-key forwarding. |
| B4 | Move video (sink textures) and backdrop (CallbackTrait pipeline) drawing to the render thread. |
| B5 | Switch over behind a setting/flag, keep the deferred viewport path one release as fallback, then remove it. |

---

## 6. Measurement and regression guards

1. **Tighter, wider budget logs.** output_watch.rs logs operator frames only
   over 50 ms (`SLOW_OPERATOR_FRAME`, line 322) and output gaps over 100 ms
   (`OUTPUT_GAP`, 318). At 60 Hz the budget is 16.7 ms. Add a second level
   (e.g. operator `ui()` > 8 ms, output gap > 25 ms) with the name of the slowest
   section. Note `SlowFrame` covers only `ui()`: the deferred output callback,
   tessellation, texture upload and present run after it in eframe and are not
   measured. Add timing in the output callback and use eframe's
   `frame.info().cpu_usage` for the full root frame.
2. **Section spans.** `profiling`/`puffin` scopes (eframe already uses the
   `profiling` crate) around each pump, `new_frame`, `persist*`, `output_viewport`,
   `fitted_font_size` misses, uploads. One-flag build for the owner's Windows PC
   that writes a puffin capture of a slide change.
3. **Atlas log.** Log when `font_atlas_fill_ratio` crosses 0.6/0.8 and when it
   resets (detect by ratio drop) - correlate with output gaps.
4. **No blocking work on the UI thread, enforced.**
   - A thread-local `UI_FRAME` flag set during `ui()` and the output callback;
     `lock_library`, the library actor's sync API, `Video::drop`, and a small
     `fs` wrapper `debug_assert!(!in_ui_frame())`. Tests that drive a full
     `ui()` through kittest then fail if a per-frame path touches them.
   - `clippy.toml` `disallowed-methods` for `std::fs::*`, `Path::is_file`,
     `Path::exists`, `std::thread::JoinHandle::join` in `crates/patmos/src/app/`
     (with explicit `#[allow]` at the few sanctioned worker sites).
5. **Frame-cost test.** A kittest harness test that changes slides 50 times with
   a song + video background + live monitor open and asserts no fit miss
   happens on the UI thread after A2 (count misses via a test counter), and no
   `lock_library` call per frame after A4 (counter).
6. **Repeat the 300 ms stall experiment** after Phase B: a deliberate 300 ms
   operator stall must no longer freeze the projector. That is the acceptance
   test for the owner's requirement.
