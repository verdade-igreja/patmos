//! The Plugins page backdrop: one live recipe behind the lyrics, and a draft beside it.
//!
//! The projector paints the live recipe. The Plugins page edits and previews the draft, and
//! can export that draft, without moving the live picture. Freeze holds the live loop only.
//! Putting the draft live copies it across and remembers it in the library.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Instant;

use eframe::egui;
use eframe::egui_wgpu::{self, CallbackTrait, wgpu};
use patmos_backdrop::{Book, ExportError, Family, Recipe, family_of};
use patmos_core::{Fade, OutputState};
use patmos_library::{Library, LibraryError};

const KEY_ON: &str = "backdrop_on";
const KEY_LOOK: &str = "backdrop_look";
const KEY_BOOK: &str = "backdrop_book";

/// Recipes shown in one page of the library, so the page never grows with the library.
pub(crate) const PAGE: usize = 4;

/// The loop slider's range, in seconds. The recipe itself allows a wider range.
const LOOP_MIN: f32 = 4.0;
const LOOP_MAX: f32 = 40.0;

static FORMAT: OnceLock<wgpu::TextureFormat> = OnceLock::new();

/// Remember the swapchain format so the first shader draw can build its pipeline.
pub(crate) fn note_format(format: wgpu::TextureFormat) {
    let _ = FORMAT.set(format);
}

/// What the operator saved, plus the draft they are designing.
pub(crate) struct State {
    pub on: bool,
    book: Book,
    family: Family,
    favorites_only: bool,
    selected: Option<u64>,
    page: usize,
    /// The name field, when it differs from the stored draft name.
    typed_name: Option<String>,
    bg_text: String,
    accent_text: String,
    live_started: Instant,
    live_held: Option<Instant>,
    draft_started: Instant,
    /// The projector should paint once: the live picture changed while it was idle.
    output_wake: bool,
    armed: Option<Recipe>,
    export_rx: Option<Receiver<ExportMsg>>,
    export_status: ExportStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExportStatus {
    Idle,
    Running(u32),
    Done,
    Failed(&'static str),
}

enum ExportMsg {
    Progress(u32, u32),
    Finished,
    Failed(ExportError),
}

/// One page of the library: the stored names that fit, and which controls are live.
pub(crate) struct LibraryView {
    pub names: Vec<String>,
    pub chosen: Option<usize>,
    pub prev: bool,
    pub next: bool,
    pub can_favorite: bool,
    pub favorite_on: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Stored {
    book: Book,
    #[serde(default)]
    family: Family,
    #[serde(default)]
    favorites_only: bool,
    #[serde(default)]
    selected: Option<u64>,
    #[serde(default)]
    page: usize,
    #[serde(default)]
    typed_name: Option<String>,
    #[serde(default)]
    bg_text: String,
    #[serde(default)]
    accent_text: String,
}

impl State {
    pub(crate) fn load(library: &Library) -> Self {
        let on = matches!(library.setting(KEY_ON).ok().flatten().as_deref(), Some("1"));
        if let Some(json) = library.setting(KEY_BOOK).ok().flatten()
            && let Ok(stored) = serde_json::from_str::<Stored>(&json)
        {
            return Self::from_stored(on, stored);
        }
        let look = library
            .setting(KEY_LOOK)
            .ok()
            .flatten()
            .and_then(|text| text.parse().ok())
            .unwrap_or(0_usize);
        let look = look.min(patmos_backdrop::LOOKS.len().saturating_sub(1));
        let book = Book::seeded(look);
        let family = family_of(book.live());
        Self::from_stored(
            on,
            Stored {
                book,
                family,
                favorites_only: false,
                selected: Some(Book::seed_id(look)),
                page: 0,
                typed_name: None,
                bg_text: String::new(),
                accent_text: String::new(),
            },
        )
    }

    fn from_stored(on: bool, stored: Stored) -> Self {
        let now = Instant::now();
        let book = stored.book.repaired();
        let mut state = Self {
            on,
            family: stored.family,
            favorites_only: stored.favorites_only,
            selected: stored.selected,
            page: stored.page,
            typed_name: stored.typed_name,
            bg_text: stored.bg_text,
            accent_text: stored.accent_text,
            book,
            live_started: now,
            live_held: None,
            draft_started: now,
            output_wake: false,
            armed: None,
            export_rx: None,
            export_status: ExportStatus::Idle,
        };
        if state.bg_text.is_empty() {
            state.bg_text = state.book.draft().colors[0].clone();
        }
        if state.accent_text.is_empty() {
            state.accent_text = state.book.draft().colors[1].clone();
        }
        if state
            .selected
            .is_some_and(|id| state.book.entry(id).is_none())
        {
            state.selected = None;
        }
        state.clamp_page();
        state
    }

    pub(crate) fn store(&self, library: &mut Library) -> Result<(), LibraryError> {
        library.set_setting(KEY_ON, if self.on { "1" } else { "0" })?;
        let stored = Stored {
            book: self.book.clone(),
            family: self.family,
            favorites_only: self.favorites_only,
            selected: self.selected,
            page: self.page,
            typed_name: self.typed_name.clone(),
            bg_text: self.bg_text.clone(),
            accent_text: self.accent_text.clone(),
        };
        let json = serde_json::to_string(&stored).unwrap_or_default();
        library.set_setting(KEY_BOOK, &json)?;
        Ok(())
    }

    /// Park the live loop while the output is frozen, and let it run again when freeze lifts.
    ///
    /// The draft clock is not parked: designing during a freeze keeps its own preview.
    pub(crate) fn sync_hold(&mut self, frozen: bool, now: Instant) {
        let was_held = self.live_held.is_some();
        if frozen && self.on {
            if self.live_held.is_none() {
                self.live_held = Some(now);
            }
        } else if let Some(held) = self.live_held.take() {
            self.live_started += now.saturating_duration_since(held);
        }
        if self.live_held.is_some() != was_held {
            self.output_wake = true;
        }
    }

    pub(crate) fn set_on(&mut self, on: bool) {
        if self.on != on {
            self.on = on;
            self.output_wake = true;
        }
    }

    /// One shot: the live picture changed, so an idle projector has to paint.
    pub(crate) fn take_output_wake(&mut self) -> bool {
        std::mem::take(&mut self.output_wake)
    }

    /// The output window has a lyric background on screen, and freeze is not holding it.
    pub(crate) fn output_moves(&self, fade: &Fade) -> bool {
        self.on && self.live_held.is_none() && (shows_lyrics(&fade.from) || shows_lyrics(&fade.to))
    }

    /// The Plugins page previews the draft on its own clock, whether or not the projector is on.
    pub(crate) fn operator_moves(&self) -> bool {
        true
    }

    pub(crate) fn exporting(&self) -> bool {
        self.export_rx.is_some()
    }

    pub(crate) fn draft(&self) -> &Recipe {
        self.book.draft()
    }

    pub(crate) fn draft_clock(&self, now: Instant) -> (Instant, Instant) {
        (self.draft_started, now)
    }

    pub(crate) fn family_index(&self) -> usize {
        self.family.index()
    }

    pub(crate) fn favorites_only(&self) -> bool {
        self.favorites_only
    }

    pub(crate) fn stored_draft_name(&self) -> &str {
        self.book.draft_name()
    }

    pub(crate) fn typed_name(&self) -> Option<&str> {
        self.typed_name.as_deref()
    }

    pub(crate) fn set_typed_name(&mut self, text: String) {
        self.typed_name = Some(text);
    }

    pub(crate) fn clear_typed_name(&mut self) {
        self.typed_name = None;
    }

    pub(crate) fn background_text(&self) -> &str {
        &self.bg_text
    }

    pub(crate) fn accent_text(&self) -> &str {
        &self.accent_text
    }

    pub(crate) fn export_status(&self) -> ExportStatus {
        self.export_status
    }

    pub(crate) fn live_name(&self) -> Option<String> {
        let print = patmos_backdrop::fingerprint(self.book.live());
        self.book
            .entries()
            .iter()
            .find(|entry| patmos_backdrop::fingerprint(&entry.recipe) == print)
            .map(|entry| entry.name.clone())
    }

    pub(crate) fn library(&self) -> LibraryView {
        let ids = self.matching();
        let start = self.page * PAGE;
        let names = ids
            .iter()
            .skip(start)
            .take(PAGE)
            .filter_map(|id| self.book.entry(*id).map(|entry| entry.name.clone()))
            .collect();
        let chosen = self.selected.and_then(|id| {
            ids.iter()
                .skip(start)
                .take(PAGE)
                .position(|found| *found == id)
        });
        let favorite_on = self
            .selected
            .and_then(|id| self.book.entry(id))
            .is_some_and(|entry| entry.favorite);
        LibraryView {
            names,
            chosen,
            prev: self.page > 0,
            next: start + PAGE < ids.len(),
            can_favorite: self
                .selected
                .is_some_and(|id| self.book.entry(id).is_some()),
            favorite_on,
        }
    }

    pub(crate) fn set_favorites(&mut self, on: bool) {
        self.favorites_only = on;
        self.page = 0;
        self.clamp_page();
    }

    pub(crate) fn set_family(&mut self, index: usize) {
        self.family = Family::from_index(index);
        self.page = 0;
        self.clamp_page();
    }

    pub(crate) fn turn_page(&mut self, delta: i32) {
        if delta < 0 && self.page > 0 {
            self.page -= 1;
        } else if delta > 0 {
            self.page += 1;
        }
        self.clamp_page();
    }

    /// Load the recipe in `slot` of the current page into the draft. The live picture stays.
    pub(crate) fn pick_slot(&mut self, slot: usize) -> bool {
        let ids = self.matching();
        let Some(id) = ids.get(self.page * PAGE + slot).copied() else {
            return false;
        };
        if !self.book.load_draft(id) {
            return false;
        }
        self.selected = Some(id);
        self.sync_fields();
        self.draft_started = Instant::now();
        true
    }

    pub(crate) fn step_scene(&mut self, delta: i32) {
        let count = patmos_backdrop::SCENES.len() as i32;
        if count <= 0 {
            return;
        }
        let scene = self.book.draft().scene as i32;
        let next = (scene + delta).rem_euclid(count) as u32;
        if next != self.book.draft().scene {
            self.book.draft_mut().scene = next;
            self.draft_started = Instant::now();
        }
    }

    pub(crate) fn set_brightness(&mut self, value: f32) {
        self.book.draft_mut().brightness = value.clamp(0.0, 1.0);
    }

    pub(crate) fn set_loop_fraction(&mut self, fraction: f32) {
        let seconds = LOOP_MIN + fraction.clamp(0.0, 1.0) * (LOOP_MAX - LOOP_MIN);
        self.book.draft_mut().loop_seconds = seconds;
    }

    pub(crate) fn loop_fraction(&self) -> f32 {
        let seconds = self.book.draft().loop_seconds;
        ((seconds - LOOP_MIN) / (LOOP_MAX - LOOP_MIN)).clamp(0.0, 1.0)
    }

    pub(crate) fn set_color_text(&mut self, slot: usize, text: String) {
        if slot == 0 {
            self.bg_text = text.clone();
        } else {
            self.accent_text = text.clone();
        }
        if let Some(hex) = normalize_hex(&text) {
            self.book.draft_mut().colors[slot.min(3)] = hex;
        }
    }

    pub(crate) fn commit_color(&mut self, slot: usize) {
        let text = if slot == 0 {
            &self.bg_text
        } else {
            &self.accent_text
        };
        if normalize_hex(text).is_none() {
            let fallback = self.book.draft().colors[slot.min(3)].clone();
            if slot == 0 {
                self.bg_text = fallback;
            } else {
                self.accent_text = fallback;
            }
        }
    }

    /// Keep the draft under `stored_name`. An empty name lets the library name it.
    pub(crate) fn save(&mut self, stored_name: &str) {
        let id = self.book.save_named(stored_name);
        self.reveal(id);
    }

    /// Copy the draft onto the projector, turn the layer on, and remember the picture.
    pub(crate) fn put_live(&mut self, stored_name: &str) {
        self.on = true;
        self.output_wake = true;
        let id = self.book.put_live(stored_name);
        self.reveal(id);
    }

    pub(crate) fn toggle_favorite(&mut self) {
        let Some(id) = self.selected else {
            return;
        };
        self.book.toggle_favorite(id);
        self.clamp_page();
    }

    /// Snapshot the draft for an export. `false` when an export is already running.
    pub(crate) fn arm_export(&mut self) -> bool {
        if self.export_rx.is_some() {
            return false;
        }
        self.armed = Some(self.book.draft().clone());
        true
    }

    /// Start the encode of the armed draft at `path`. `None` is the operator cancelling.
    pub(crate) fn start_export(&mut self, path: Option<PathBuf>) {
        let recipe = self.armed.take();
        let Some(path) = path else {
            return;
        };
        let Some(recipe) = recipe else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        let progress = tx.clone();
        let spawned = std::thread::Builder::new()
            .name("patmos-backdrop-export".to_owned())
            .spawn(move || {
                let result = patmos_backdrop::export_video(&recipe, &path, |done, total| {
                    let _ = progress.send(ExportMsg::Progress(done, total));
                });
                let _ = match result {
                    Ok(()) => tx.send(ExportMsg::Finished),
                    Err(err) => tx.send(ExportMsg::Failed(err)),
                };
            });
        if spawned.is_err() {
            self.export_status = ExportStatus::Failed("plugins-export-failed");
            return;
        }
        self.export_rx = Some(rx);
        self.export_status = ExportStatus::Running(0);
    }

    pub(crate) fn poll_export(&mut self) {
        let Some(rx) = &self.export_rx else {
            return;
        };
        loop {
            match rx.try_recv() {
                Ok(ExportMsg::Progress(done, total)) => {
                    let percent = done.saturating_mul(100).checked_div(total).unwrap_or(0);
                    self.export_status = ExportStatus::Running(percent);
                }
                Ok(ExportMsg::Finished) => {
                    self.export_status = ExportStatus::Done;
                    self.export_rx = None;
                    return;
                }
                Ok(ExportMsg::Failed(err)) => {
                    log::warn!("backdrop export: {err}");
                    self.export_status = ExportStatus::Failed(export_failure(&err));
                    self.export_rx = None;
                    return;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.export_status = ExportStatus::Failed("plugins-export-failed");
                    self.export_rx = None;
                    return;
                }
            }
        }
    }

    fn reveal(&mut self, id: u64) {
        self.selected = Some(id);
        self.family = family_of(self.book.draft());
        if !self.matching().contains(&id) {
            self.favorites_only = false;
        }
        if let Some(index) = self.matching().iter().position(|found| *found == id) {
            self.page = index / PAGE;
        }
        self.sync_fields();
    }

    fn sync_fields(&mut self) {
        self.bg_text = self.book.draft().colors[0].clone();
        self.accent_text = self.book.draft().colors[1].clone();
        self.typed_name = None;
    }

    fn matching(&self) -> Vec<u64> {
        let mut rows: Vec<_> = self
            .book
            .entries()
            .iter()
            .filter(|entry| {
                family_of(&entry.recipe) == self.family && (!self.favorites_only || entry.favorite)
            })
            .collect();
        rows.sort_by(|left, right| {
            right
                .favorite
                .cmp(&left.favorite)
                .then(left.id.cmp(&right.id))
        });
        rows.into_iter().map(|entry| entry.id).collect()
    }

    fn clamp_page(&mut self) {
        let pages = self.matching().len().div_ceil(PAGE).max(1);
        if self.page >= pages {
            self.page = pages - 1;
        }
    }
}

fn export_failure(err: &ExportError) -> &'static str {
    match err {
        ExportError::NoFfmpeg(_) => "plugins-export-no-ffmpeg",
        ExportError::Gpu(_) | ExportError::Encode(_) => "plugins-export-failed",
    }
}

fn normalize_hex(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{hex}").to_ascii_lowercase())
}

/// A file name for the draft, with a safe stem.
pub(crate) fn export_file_name(name: &str) -> String {
    let stem: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let stem = stem.split_whitespace().collect::<Vec<_>>().join(" ");
    let stem = if stem.is_empty() { "backdrop" } else { &stem };
    format!("{stem}.mp4")
}

/// A show state whose background layer is on. That is the picture this plugin replaces.
pub(crate) fn shows_lyrics(state: &OutputState) -> bool {
    matches!(
        state,
        OutputState::Show {
            background: Some(_),
            ..
        }
    )
}

/// The live picture, cheap enough to hand to the output window for one frame.
#[derive(Clone)]
pub(crate) struct Picture {
    on: bool,
    recipe: Recipe,
    started: Instant,
    held: Option<Instant>,
}

impl State {
    pub(crate) fn picture(&self) -> Picture {
        Picture {
            on: self.on,
            recipe: self.book.live().clone(),
            started: self.live_started,
            held: self.live_held,
        }
    }
}

impl Picture {
    pub(crate) fn output_moves(&self, fade: &Fade) -> bool {
        self.on && self.held.is_none() && (shows_lyrics(&fade.from) || shows_lyrics(&fade.to))
    }

    fn sample(&self, now: Instant) -> Option<Sample> {
        if !self.on {
            return None;
        }
        Some(Sample {
            recipe: self.recipe.clone(),
            started: self.started,
            at: self.held.unwrap_or(now),
        })
    }
}

/// One moment of the live loop.
pub(crate) struct Sample {
    recipe: Recipe,
    started: Instant,
    at: Instant,
}

impl Sample {
    pub(crate) fn paint(&self, painter: &egui::Painter, rect: egui::Rect, opacity: f32) {
        paint_at(painter, rect, &self.recipe, self.started, self.at, opacity);
    }
}

/// The Plugins page preview of the draft: black, then the loop.
pub(crate) fn paint_preview(
    painter: &egui::Painter,
    rect: egui::Rect,
    recipe: &Recipe,
    started: Instant,
    at: Instant,
) {
    painter.rect_filled(rect, 0.0, egui::Color32::BLACK);
    paint_at(painter, rect, recipe, started, at, 1.0);
}

fn paint_at(
    painter: &egui::Painter,
    rect: egui::Rect,
    recipe: &Recipe,
    started: Instant,
    at: Instant,
    opacity: f32,
) {
    if opacity <= 0.0 || rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    let pixels_per_point = painter.ctx().pixels_per_point();
    let width = (rect.width() * pixels_per_point).round().max(1.0) as u32;
    let height = (rect.height() * pixels_per_point).round().max(1.0) as u32;
    let origin = [
        rect.left() * pixels_per_point,
        rect.top() * pixels_per_point,
    ];
    let elapsed = at.saturating_duration_since(started).as_secs_f32();
    let phase = patmos_backdrop::phase(elapsed, recipe.loop_seconds);
    let uniforms = patmos_backdrop::Uniforms::new(recipe, width, height, phase)
        .with_origin(origin)
        .with_opacity(opacity);
    painter.add(egui::Shape::Callback(
        egui_wgpu::Callback::new_paint_callback(
            rect,
            Draw {
                uniforms,
                slot: AtomicUsize::new(0),
            },
        ),
    ));
}

struct Draw {
    uniforms: patmos_backdrop::Uniforms,
    slot: AtomicUsize,
}

impl CallbackTrait for Draw {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if resources.get::<patmos_backdrop::Engine>().is_none() {
            let Some(format) = FORMAT.get().copied() else {
                return Vec::new();
            };
            resources.insert(patmos_backdrop::Engine::new(device, format));
        }
        let Some(engine) = resources.get::<patmos_backdrop::Engine>() else {
            return Vec::new();
        };
        let slot = engine.write(queue, &self.uniforms);
        self.slot.store(slot, Ordering::Relaxed);
        Vec::new()
    }

    fn paint(
        &self,
        info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(engine) = resources.get::<patmos_backdrop::Engine>() else {
            return;
        };
        let Some((x, y, width, height)) = scissor(&info) else {
            return;
        };
        pass.set_scissor_rect(x, y, width, height);
        engine.draw(pass, self.slot.load(Ordering::Relaxed));
    }
}

/// The callback rect clipped to what egui is actually showing, in framebuffer pixels.
fn scissor(info: &egui::PaintCallbackInfo) -> Option<(u32, u32, u32, u32)> {
    let view = info.viewport_in_pixels();
    let clip = info.clip_rect_in_pixels();
    let x0 = view.left_px.max(clip.left_px).max(0);
    let y0 = view.top_px.max(clip.top_px).max(0);
    let x1 = (view.left_px + view.width_px)
        .min(clip.left_px + clip.width_px)
        .min(info.screen_size_px[0] as i32);
    let y1 = (view.top_px + view.height_px)
        .min(clip.top_px + clip.height_px)
        .min(info.screen_size_px[1] as i32);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some((x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32))
}

/// Run `body` with the generated layer when the plugin is on.
pub(crate) fn paint_with<R>(
    picture: &Picture,
    now: Instant,
    body: impl FnOnce(Option<&dyn Fn(&egui::Painter, egui::Rect, f32)>) -> R,
) -> R {
    let sample = picture.sample(now);
    let paint = |painter: &egui::Painter, rect: egui::Rect, opacity: f32| {
        if let Some(sample) = &sample {
            sample.paint(painter, rect, opacity);
        }
    };
    let layer = sample.is_some().then_some(&paint as _);
    body(layer)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn unfreezing_continues_from_the_held_frame_and_the_draft_clock_does_not_move() {
        let mut state = State::load(&Library::open_in_memory().expect("library"));
        state.on = true;
        let start = Instant::now();
        state.live_started = start;
        state.draft_started = start;
        let frozen_at = start + Duration::from_secs(4);
        state.sync_hold(true, frozen_at);
        assert!(state.take_output_wake(), "freezing wakes the projector");
        let later = frozen_at + Duration::from_secs(10);
        state.sync_hold(true, later);
        let parked = state.picture().sample(later).expect("on");
        assert_eq!(parked.at, frozen_at);
        state.sync_hold(false, later);
        let running = state.picture().sample(later).expect("on");
        assert_eq!(
            running.at.saturating_duration_since(running.started),
            Duration::from_secs(4)
        );
        assert_eq!(state.draft_started, start);
        assert!(state.take_output_wake(), "unfreezing wakes the projector");
        assert!(!state.take_output_wake());
    }

    #[test]
    fn turning_the_layer_on_and_putting_a_recipe_live_wake_the_projector_once() {
        let mut state = State::load(&Library::open_in_memory().expect("library"));
        assert!(!state.take_output_wake());
        state.set_on(true);
        assert!(state.take_output_wake());
        assert!(!state.take_output_wake());
        state.put_live("Evening");
        assert!(state.take_output_wake());
    }

    #[test]
    fn editing_the_draft_leaves_the_live_picture_until_it_is_put_live() {
        let mut library = Library::open_in_memory().expect("library");
        let mut state = State::load(&library);
        let live = state.book.live().clone();
        state.set_brightness(0.12);
        assert_eq!(state.book.live(), &live);
        state.put_live("");
        assert!(state.on);
        assert!((state.book.live().brightness - 0.12).abs() < 1e-5);
        let saved = state.book.entries().len();
        state.put_live("");
        assert_eq!(
            state.book.entries().len(),
            saved,
            "using it again does not add a row"
        );
        state.store(&mut library).expect("store");
        let loaded = State::load(&library);
        assert!(loaded.on);
        assert!((loaded.book.live().brightness - 0.12).abs() < 1e-5);
    }

    #[test]
    fn the_library_page_groups_by_colour_and_a_pick_does_not_go_live() {
        let mut state = State::load(&Library::open_in_memory().expect("library"));
        let live = state.book.live().clone();
        state.set_family(Family::Gold.index());
        let gold = state.library();
        assert_eq!(gold.names.len(), 2);
        assert!(state.pick_slot(0));
        assert_eq!(state.book.live(), &live);
        assert_eq!(family_of(state.book.draft()), Family::Gold);
        state.set_favorites(true);
        assert!(state.library().names.is_empty());
    }

    #[test]
    fn a_file_name_keeps_letters_and_drops_the_rest() {
        assert_eq!(export_file_name("look:aurora"), "look aurora.mp4");
        assert_eq!(export_file_name("..."), "backdrop.mp4");
    }
}
