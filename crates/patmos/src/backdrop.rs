//! The Fundo animado backdrop: one live recipe behind the lyrics, and a draft beside it.
//!
//! The projector paints the live recipe. A click on a tile puts that look live at once. The
//! quick panel and the editor change the draft, preview it and export it without moving the
//! live picture, until "Usar agora". Freeze holds the live loop only.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use eframe::egui;
use eframe::egui_wgpu::{self, CallbackTrait, wgpu};
use patmos_backdrop::{Book, ExportError, FIELDS, Family, LIGHTS, Recipe, family_of, fingerprint};
use patmos_core::{BackgroundKey, Fade, OutputState};
use patmos_library::{Library, LibraryError};

const KEY_ON: &str = "backdrop_on";
const KEY_LOOK: &str = "backdrop_look";
const KEY_BOOK: &str = "backdrop_book";
const KEY_EXPORT: &str = "backdrop_export";

/// The loop slider's range, in seconds. The recipe itself allows a wider range.
pub(crate) const LOOP_MIN: f32 = 2.0;
pub(crate) const LOOP_MAX: f32 = 60.0;

/// Which screen the editor shows. In memory only; the editor opens on the first one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum EditorTab {
    /// A style, the colours and two sliders.
    #[default]
    Start,
    /// The palettes and the four colours, opened from the first screen.
    Colours,
    /// Mais ajustes: the finish and the tempo.
    Basico,
    Cores,
    Camadas,
}

/// A named export size. The card shows Full HD, 4K, HD, 5760×1200, portrait and Projetor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ExportSize {
    #[default]
    FullHd,
    Uhd,
    Hd,
    Projector,
    Wide,
    Portrait,
}

impl ExportSize {
    pub(crate) fn from_card(index: usize) -> Self {
        match index {
            1 => Self::Uhd,
            2 => Self::Hd,
            3 => Self::Wide,
            4 => Self::Portrait,
            5 => Self::Projector,
            _ => Self::FullHd,
        }
    }

    pub(crate) fn card_index(self) -> usize {
        match self {
            Self::FullHd => 0,
            Self::Uhd => 1,
            Self::Hd => 2,
            Self::Wide => 3,
            Self::Portrait => 4,
            Self::Projector => 5,
        }
    }
}

/// Size, frame rate and format of the next export. Saved as an app setting, never in a recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ExportChoices {
    #[serde(default)]
    size: ExportSize,
    #[serde(default = "default_fps")]
    fps: u32,
    #[serde(default)]
    format: StoredFormat,
}

fn default_fps() -> u32 {
    patmos_backdrop::FPS
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredFormat {
    #[default]
    H264,
    ProRes,
}

impl From<StoredFormat> for patmos_backdrop::ExportFormat {
    fn from(format: StoredFormat) -> Self {
        match format {
            StoredFormat::H264 => Self::H264,
            StoredFormat::ProRes => Self::ProRes,
        }
    }
}

impl From<patmos_backdrop::ExportFormat> for StoredFormat {
    fn from(format: patmos_backdrop::ExportFormat) -> Self {
        match format {
            patmos_backdrop::ExportFormat::H264 => Self::H264,
            patmos_backdrop::ExportFormat::ProRes => Self::ProRes,
        }
    }
}

impl Default for ExportChoices {
    fn default() -> Self {
        Self {
            size: ExportSize::FullHd,
            fps: patmos_backdrop::FPS,
            format: StoredFormat::H264,
        }
    }
}

impl ExportChoices {
    fn cleaned(self) -> Self {
        let fps = match self.fps {
            30 | 60 => self.fps,
            _ => 24,
        };
        Self { fps, ..self }
    }

    pub(crate) fn fps_index(self) -> usize {
        match self.fps {
            30 => 1,
            60 => 2,
            _ => 0,
        }
    }

    pub(crate) fn format_index(self) -> usize {
        match self.format {
            StoredFormat::H264 => 0,
            StoredFormat::ProRes => 1,
        }
    }
}

/// The filter: everything, the favourites, then one colour family each.
pub(crate) const FILTER_ALL: usize = 0;
pub(crate) const FILTER_FAVORITES: usize = 1;
pub(crate) const FILTERS: usize = 2 + Family::ALL.len();

/// Which colour slot a swatch or "Outra…" sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Field,
    Light,
    Light2,
    Light3,
}

impl Slot {
    /// Index in `Recipe::colors`.
    pub(crate) fn color_index(self) -> usize {
        match self {
            Self::Field => 0,
            Self::Light => 1,
            Self::Light2 => 2,
            Self::Light3 => 3,
        }
    }
}

/// What "Desfazer" puts back in the fundo editor: the recipe and the typed name.
#[derive(Clone, Debug)]
pub(crate) struct DraftSnapshot {
    recipe: Recipe,
    typed_name: Option<String>,
}

/// Names a control whose changes in a row are one step: its kind and the layer it works on.
pub(crate) type ChangeGroup = (&'static str, usize);

const HISTORY_CAP: usize = 100;

/// The fundo editor as it was when the sheet closed with unsaved changes.
#[derive(Clone, Debug)]
pub(crate) struct EditorCapture {
    recipe: Recipe,
    typed_name: Option<String>,
    selected: Option<u64>,
    tab: EditorTab,
    movement: usize,
}

/// What the operator saved, plus the draft they are changing.
pub(crate) struct State {
    pub on: bool,
    book: Book,
    /// The looks items wear as their own, in order.
    worn: Vec<u64>,
    filter: usize,
    /// The look the quick panel works on. `None` for a new background.
    selected: Option<u64>,
    /// The editor's name field, when it differs from the stored draft name.
    typed_name: Option<String>,
    /// The editor is open in place of the grid.
    editing: bool,
    /// The open tab. Not saved.
    editor_tab: EditorTab,
    /// Which movement Camadas adjusts. Not saved.
    chosen_movement: usize,
    /// Sample lyrics over the preview. Not saved.
    lyrics: bool,
    /// Typed BPM, as shown in the field. Empty when the speed is not locked to a tempo.
    bpm_text: String,
    /// Beats per cycle, as shown in the field.
    beats_text: String,
    /// The tempo the loop follows, after clamp. `None` when the BPM field is empty.
    tempo_bpm: Option<f32>,
    /// Whole beats of one cycle while a tempo is set. Default 4, one bar of 4/4.
    cycle_beats: f32,
    /// "Outra…" is asking for a colour: which slot, and the text typed so far.
    other: Option<(Slot, String)>,
    /// The editor's colour picker: which slot, and the hex in the field.
    picker: Option<(Slot, String)>,
    /// "Apagar" is asking first.
    deleting: Option<u64>,
    live_started: Instant,
    live_held: Option<Instant>,
    draft_started: Instant,
    /// The projector should paint once: the live picture changed while it was idle.
    output_wake: bool,
    armed: Option<(Recipe, String)>,
    export_rx: Option<Receiver<ExportMsg>>,
    export_status: ExportStatus,
    /// ffmpeg was found at start. Without it "Exportar vídeo…" is dimmed.
    pub(crate) can_export: bool,
    /// The options card is open, waiting for Exportar… or Cancelar.
    export_card: bool,
    export_choices: ExportChoices,
    /// The file just written, for "Mostrar na pasta".
    export_path: Option<PathBuf>,
    reveal_export: bool,
    /// The digest of the video just exported, until the application takes it.
    exported: Option<String>,
    /// The tiles' still pictures.
    pub stills: Stills,
    /// Modelos… is showing the ready looks. In memory only.
    modelos: bool,
    /// Search in Modelos. In memory only.
    modelos_search: String,
    /// "Manter minhas cores". In memory only.
    keep_colours: bool,
    /// What "Sortear" leaves as it is: movement, colours, settings. In memory only.
    locks: [bool; 3],
    /// The draft from before the last look was applied.
    /// What "Desfazer" gives back in the editor, newest last. Each opening starts empty.
    history: Vec<DraftSnapshot>,
    /// The control being dragged or typed in: all it does is one step of the history.
    change_group: Option<ChangeGroup>,
    /// Visible Modelos tiles, as fingerprints, from the last frame.
    modelos_visible: Vec<String>,
    /// One still at a time, only for tiles that are on screen.
    modelo_queue: StillQueue,
    /// The name being typed in the head; `None` while it is only shown.
    name_edit: Option<String>,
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
    /// The digest of the file, so a later import of it is known.
    Finished(Option<String>),
    Failed(ExportError),
}

/// Gives `renderer` the live look's shaders, compiled once for both windows. `gpu` is the
/// operator window's, whose renderer has them since its first frame.
pub(crate) fn share_engine(
    gpu: &egui_wgpu::RenderState,
    renderer: &mut egui_wgpu::Renderer,
    format: wgpu::TextureFormat,
) {
    let engine = gpu
        .renderer
        .read()
        .callback_resources
        .get::<patmos_backdrop::Engine>()
        .map(|engine| engine.for_renderer(format));
    if let Some(engine) = engine {
        renderer.callback_resources.insert(engine);
    }
}

/// One tile of the grid, before the page translates its name.
pub(crate) struct Tile {
    pub id: u64,
    pub stored_name: String,
    pub favorite: bool,
    pub live: bool,
    pub selected: bool,
    pub recipe: Recipe,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Stored {
    book: Book,
    #[serde(default)]
    filter: usize,
    #[serde(default)]
    selected: Option<u64>,
}

impl State {
    pub(crate) fn load(library: &Library) -> Self {
        let mut state = if let Some(json) = library.setting(KEY_BOOK).ok().flatten()
            && let Ok(stored) = serde_json::from_str::<Stored>(&json)
        {
            Self::from_stored(false, stored)
        } else {
            let look = library
                .setting(KEY_LOOK)
                .ok()
                .flatten()
                .and_then(|text| text.parse().ok())
                .unwrap_or(0_usize);
            let look = look.min(patmos_backdrop::LOOKS.len().saturating_sub(1));
            Self::from_stored(
                false,
                Stored {
                    book: Book::seeded(look),
                    filter: FILTER_ALL,
                    selected: Some(Book::seed_id(look)),
                },
            )
        };
        state.export_choices = load_export_choices(library);
        state
    }

    fn from_stored(on: bool, stored: Stored) -> Self {
        let now = Instant::now();
        let mut state = Self {
            on,
            book: stored.book.repaired(),
            worn: Vec::new(),
            filter: stored.filter.min(FILTERS - 1),
            selected: stored.selected,
            typed_name: None,
            editing: false,
            editor_tab: EditorTab::Start,
            chosen_movement: 0,
            lyrics: false,
            bpm_text: String::new(),
            beats_text: String::new(),
            tempo_bpm: None,
            cycle_beats: 4.0,
            other: None,
            picker: None,
            deleting: None,
            live_started: now,
            live_held: None,
            draft_started: now,
            output_wake: false,
            armed: None,
            export_rx: None,
            export_status: ExportStatus::Idle,
            can_export: patmos_backdrop::ffmpeg_available(),
            export_card: false,
            export_choices: ExportChoices::default(),
            export_path: None,
            reveal_export: false,
            exported: None,
            stills: Stills::default(),
            modelos: false,
            modelos_search: String::new(),
            keep_colours: false,
            locks: [false; 3],
            history: Vec::new(),
            change_group: None,
            modelos_visible: Vec::new(),
            modelo_queue: StillQueue::default(),
            name_edit: None,
        };
        // The page opens on the live look, unchanged: half-made changes are not kept.
        let start = state.book.live_id().or(state.selected);
        state.selected = start.filter(|id| state.book.entry(*id).is_some());
        if let Some(id) = state.selected {
            state.book.load_draft(id);
        }
        state
    }

    /// Give the renderer the shader engine, and compile the saved looks in the background so a
    /// click shows its look at once. `wake` runs off the UI thread when a look became ready.
    pub(crate) fn use_gpu(
        &self,
        gpu: &egui_wgpu::RenderState,
        wake: impl Fn() + Send + Sync + 'static,
    ) {
        let engine = patmos_backdrop::Engine::new(&gpu.device, gpu.target_format, wake);
        for entry in self.book.entries() {
            engine.warm(&entry.recipe);
        }
        // The last one asked for compiles first.
        engine.warm(self.book.live());
        gpu.renderer.write().callback_resources.insert(engine);
    }

    pub(crate) fn store(&self, library: &mut Library) -> Result<(), LibraryError> {
        library.set_setting(KEY_ON, if self.on { "1" } else { "0" })?;
        let stored = Stored {
            book: self.book.clone(),
            filter: self.filter,
            selected: self.selected,
        };
        let json = serde_json::to_string(&stored).unwrap_or_default();
        library.set_setting(KEY_BOOK, &json)?;
        let export = serde_json::to_string(&self.export_choices).unwrap_or_default();
        library.set_setting(KEY_EXPORT, &export)?;
        Ok(())
    }

    /// Park the live loop while the output is frozen, and let it run again when freeze lifts.
    ///
    /// The draft clock is not parked: designing during a freeze keeps its own preview.
    pub(crate) fn sync_hold(&mut self, frozen: bool, now: Instant) {
        let was_held = self.live_held.is_some();
        if frozen && (self.on || !self.worn.is_empty()) {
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
        let moves = |state: &OutputState| {
            let worn = matches!(
                state,
                OutputState::Show { background: Some(key), .. } if key.look_id().is_some()
            );
            (self.on || worn) && shows_lyrics(state)
        };
        self.live_held.is_none() && (moves(&fade.from) || moves(&fade.to))
    }

    /// The page previews the draft on its own clock, whether or not the projector is on.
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

    pub(crate) fn filter(&self) -> usize {
        self.filter
    }

    pub(crate) fn set_filter(&mut self, filter: usize) {
        self.filter = filter.min(FILTERS - 1);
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

    pub(crate) fn export_status(&self) -> ExportStatus {
        self.export_status
    }

    pub(crate) fn export_card(&self) -> bool {
        self.export_card
    }

    pub(crate) fn export_format(&self) -> patmos_backdrop::ExportFormat {
        self.export_choices.format.into()
    }

    #[cfg(test)]
    pub(crate) fn export_size_index(&self) -> usize {
        self.export_choices.size.card_index()
    }

    /// The size the card lights. A saved Projetor with none open shows Full HD and leaves
    /// the setting alone.
    pub(crate) fn shown_export_size_index(&self, projector_open: bool) -> usize {
        if self.export_choices.size == ExportSize::Projector && !projector_open {
            ExportSize::FullHd.card_index()
        } else {
            self.export_choices.size.card_index()
        }
    }

    pub(crate) fn export_fps_index(&self) -> usize {
        self.export_choices.fps_index()
    }

    pub(crate) fn export_format_index(&self) -> usize {
        self.export_choices.format_index()
    }

    pub(crate) fn set_export_size_index(&mut self, index: usize) {
        self.export_choices.size = ExportSize::from_card(index);
    }

    pub(crate) fn set_export_fps_index(&mut self, index: usize) {
        self.export_choices.fps = match index {
            1 => 30,
            2 => 60,
            _ => 24,
        };
    }

    pub(crate) fn set_export_format(&mut self, format: patmos_backdrop::ExportFormat) {
        self.export_choices.format = format.into();
    }

    pub(crate) fn set_export_format_index(&mut self, index: usize) {
        self.set_export_format(if index == 1 {
            patmos_backdrop::ExportFormat::ProRes
        } else {
            patmos_backdrop::ExportFormat::H264
        });
    }

    /// Pixel size, frame rate and codec for the armed export.
    pub(crate) fn export_options(
        &self,
        projector: Option<[u32; 2]>,
    ) -> patmos_backdrop::ExportOptions {
        let (width, height) = match self.export_choices.size {
            ExportSize::FullHd => (patmos_backdrop::WIDTH, patmos_backdrop::HEIGHT),
            ExportSize::Uhd => (3840, 2160),
            ExportSize::Hd => (1280, 720),
            ExportSize::Wide => (5760, 1200),
            ExportSize::Portrait => (1080, 1920),
            ExportSize::Projector => {
                let [width, height] =
                    projector.unwrap_or([patmos_backdrop::WIDTH, patmos_backdrop::HEIGHT]);
                patmos_backdrop::even_size(width, height)
            }
        };
        patmos_backdrop::ExportOptions {
            width,
            height,
            fps: self.export_choices.fps,
            format: self.export_choices.format.into(),
        }
    }

    pub(crate) fn close_export_card(&mut self) {
        self.export_card = false;
        self.armed = None;
    }

    /// Once after a successful export: the window offers "Mostrar na pasta".
    pub(crate) fn take_export_offer(&mut self) -> bool {
        if !self.reveal_export {
            return false;
        }
        self.reveal_export = false;
        true
    }

    /// The finished file, for the operator's "Mostrar na pasta" click.
    pub(crate) fn take_export_reveal(&mut self) -> Option<PathBuf> {
        if self.export_status != ExportStatus::Done {
            return None;
        }
        self.export_path.clone()
    }

    /// Why the last export failed, as a message key.
    pub(crate) fn export_failure(&self) -> Option<&'static str> {
        match self.export_status {
            ExportStatus::Failed(key) => Some(key),
            _ => None,
        }
    }

    /// How far the running export is.
    pub(crate) fn export_percent(&self) -> Option<u32> {
        match self.export_status {
            ExportStatus::Running(percent) => Some(percent),
            _ => None,
        }
    }

    /// Marks an export finished, for tests that do not run the encoder.
    #[cfg(test)]
    pub(crate) fn finish_export_for_test(&mut self, path: PathBuf) {
        self.export_path = Some(path);
        self.export_status = ExportStatus::Done;
        self.export_rx = None;
        self.reveal_export = true;
    }

    pub(crate) fn editing(&self) -> bool {
        self.editing
    }

    pub(crate) fn other(&self) -> Option<&(Slot, String)> {
        self.other.as_ref()
    }

    pub(crate) fn picker(&self) -> Option<&(Slot, String)> {
        self.picker.as_ref()
    }

    pub(crate) fn deleting(&self) -> Option<u64> {
        self.deleting
    }

    /// The recipe of look `id`, without loading it into the draft or putting it live.
    pub(crate) fn look_recipe(&self, id: u64) -> Option<Recipe> {
        self.book.entry(id).map(|entry| entry.recipe.clone())
    }

    /// The stored name of look `id`, if it is in the book.
    pub(crate) fn look_stored_name(&self, id: u64) -> Option<String> {
        self.book.entry(id).map(|entry| entry.name.clone())
    }

    /// The stored name of the look on the projector, if it is in the book.
    pub(crate) fn live_name(&self) -> Option<String> {
        let id = self.book.live_id()?;
        self.book.entry(id).map(|entry| entry.name.clone())
    }

    pub(crate) fn entry_name(&self, id: u64) -> Option<&str> {
        self.book.entry(id).map(|entry| entry.name.as_str())
    }

    pub(crate) fn selected(&self) -> Option<u64> {
        self.selected
    }

    /// The selected look's stored name, or `None` for a new background.
    pub(crate) fn selected_name(&self) -> Option<&str> {
        self.selected.and_then(|id| self.entry_name(id))
    }

    /// The movement of the selected look as saved.
    pub(crate) fn selected_scene(&self) -> Option<u32> {
        let entry = self.book.entry(self.selected?)?;
        Some(entry.recipe.scene)
    }

    /// The draft differs from the selected look: "Usar agora" saves a variation.
    pub(crate) fn changed(&self) -> bool {
        match self.selected.and_then(|id| self.book.entry(id)) {
            Some(entry) => fingerprint(&entry.recipe) != fingerprint(self.book.draft()),
            None => true,
        }
    }

    /// The selected look is on the projector as it is: "Usar agora" has nothing to do.
    ///
    /// After Salvar the entry and the live picture can differ, so the pictures are
    /// compared too: otherwise "Usar agora" would be off just when it is needed.
    pub(crate) fn live_and_unchanged(&self) -> bool {
        self.on
            && !self.changed()
            && self.selected.is_some()
            && self.selected == self.book.live_id()
            && self
                .selected
                .and_then(|id| self.book.entry(id))
                .is_some_and(|entry| fingerprint(&entry.recipe) == fingerprint(self.book.live()))
    }

    /// How many looks the book holds, whatever the filter shows.
    #[cfg(test)]
    pub(crate) fn look_count(&self) -> usize {
        self.book.entries().len()
    }

    /// Every look the filter keeps, in the order they were added.
    pub(crate) fn tiles(&self) -> Vec<Tile> {
        self.tiles_where(|entry| self.keeps(entry))
    }

    /// Every look, whatever the filter: the Animados row of the Fundos strip.
    pub(crate) fn all_tiles(&self) -> Vec<Tile> {
        self.tiles_where(|_| true)
    }

    /// The looks the church made or keeps: the saved ones, a shipped one marked as favorite, and
    /// the one on the projector. The library's wall lists these; the models stay in the editor.
    pub(crate) fn kept_tiles(&self) -> Vec<Tile> {
        let live = self.on.then(|| self.book.live_id()).flatten();
        self.tiles_where(|entry| {
            !self.book.is_stock(entry.id) || entry.favorite || live == Some(entry.id)
        })
    }

    fn tiles_where(&self, keep: impl Fn(&patmos_backdrop::Entry) -> bool) -> Vec<Tile> {
        let live = self.on.then(|| self.book.live_id()).flatten();
        self.book
            .entries()
            .iter()
            .filter(|entry| keep(entry))
            .map(|entry| Tile {
                id: entry.id,
                stored_name: entry.name.clone(),
                favorite: entry.favorite,
                live: live == Some(entry.id),
                selected: self.selected == Some(entry.id),
                recipe: entry.recipe.clone(),
            })
            .collect()
    }

    fn keeps(&self, entry: &patmos_backdrop::Entry) -> bool {
        match self.filter {
            FILTER_ALL => true,
            FILTER_FAVORITES => entry.favorite,
            family => family_of(&entry.recipe) == Family::from_index(family - 2),
        }
    }

    /// The swatch of each slot that is the draft's colour, or `None` for another colour.
    pub(crate) fn swatch(&self, slot: Slot) -> Option<usize> {
        let hex = &self.book.draft().colors[slot.color_index()];
        match slot {
            Slot::Field => patmos_backdrop::swatch_position(&FIELDS, hex),
            Slot::Light | Slot::Light2 | Slot::Light3 => {
                patmos_backdrop::swatch_position(&LIGHTS, hex)
            }
        }
    }

    /// The scheme whose four colours are the draft's, or `None` after a colour change.
    pub(crate) fn scheme(&self) -> Option<usize> {
        self.book.draft().palette_index()
    }

    /// One click on a scheme: the four colours, nothing else.
    pub(crate) fn apply_scheme(&mut self, index: usize) {
        let Some(palette) = patmos_backdrop::PALETTES.get(index) else {
            return;
        };
        *self.book.draft_mut() = self.book.draft().clone().with_palette(palette.colors);
        self.sync_picker_hex();
    }

    /// The light colour's word, for a variation's name.
    pub(crate) fn light_word(&self, en: bool) -> &'static str {
        let swatch = patmos_backdrop::nearest_light(&self.book.draft().colors[1]);
        if en { swatch.en } else { swatch.pt }
    }

    /// One click on a tile: select it and put it on the projector.
    pub(crate) fn click_tile(&mut self, id: u64) -> bool {
        let Some(name) = self.entry_name(id).map(str::to_owned) else {
            return false;
        };
        self.select(id);
        self.put_live(&name);
        true
    }

    /// A click with "Publicar com um clique" off: the look is selected, the projector keeps
    /// what it shows.
    pub(crate) fn select_look(&mut self, id: u64) -> bool {
        self.select(id)
    }

    /// Load `id` into the draft and the quick panel. Unsaved swatch changes are dropped.
    fn select(&mut self, id: u64) -> bool {
        if !self.book.load_draft(id) {
            return false;
        }
        self.selected = Some(id);
        self.typed_name = None;
        self.draft_started = Instant::now();
        self.picker = None;
        self.clear_typed_bpm();
        true
    }

    /// A swatch: the preview changes, the projector does not.
    pub(crate) fn pick(&mut self, slot: Slot, index: usize) {
        let swatch = match slot {
            Slot::Field => FIELDS.get(index),
            Slot::Light | Slot::Light2 | Slot::Light3 => LIGHTS.get(index),
        };
        if let Some(swatch) = swatch {
            self.set_color(slot, swatch.hex);
        }
    }

    fn set_color(&mut self, slot: Slot, hex: &str) {
        let draft = self.book.draft().clone();
        *self.book.draft_mut() = match slot {
            Slot::Field => draft.with_field(hex),
            Slot::Light => draft.with_light(hex),
            Slot::Light2 => draft.with_accent(2, hex),
            Slot::Light3 => draft.with_accent(3, hex),
        };
        self.sync_picker_hex();
    }

    /// "Outra…": the editor opens the picker; the quick panel asks for a code.
    pub(crate) fn ask_other(&mut self, slot: Slot) {
        let hex = self.book.draft().colors[slot.color_index()].clone();
        if self.editing {
            self.other = None;
            self.picker = Some((slot, hex));
        } else {
            self.picker = None;
            self.other = Some((slot, hex));
        }
    }

    /// The picker changed the draft colour. The projector stays.
    pub(crate) fn set_picker_color(&mut self, hex: &str) {
        let Some((slot, text)) = &mut self.picker else {
            return;
        };
        let slot = *slot;
        *text = hex.to_owned();
        if let Some(hex) = normalize_hex(hex) {
            self.set_color(slot, &hex);
        }
    }

    pub(crate) fn type_picker(&mut self, text: String) {
        if let Some((_, typed)) = &mut self.picker {
            *typed = text;
        }
    }

    pub(crate) fn close_picker(&mut self) {
        self.picker = None;
    }

    fn sync_picker_hex(&mut self) {
        if let Some((slot, text)) = &mut self.picker {
            *text = self.book.draft().colors[slot.color_index()].clone();
        }
    }

    pub(crate) fn type_other(&mut self, text: String) {
        if let Some((_, typed)) = &mut self.other {
            *typed = text;
        }
    }

    /// The prompt's answer. A colour that is not "#rrggbb" keeps the prompt open.
    pub(crate) fn answer_other(&mut self, confirm: bool) {
        let Some((slot, text)) = self.other.take() else {
            return;
        };
        if !confirm {
            return;
        }
        match normalize_hex(&text) {
            Some(hex) => self.set_color(slot, &hex),
            None => self.other = Some((slot, text)),
        }
    }

    /// Movement `index` (0 is the base scene) shows `scene`. A change restarts the preview.
    pub(crate) fn set_movement(&mut self, index: usize, scene: usize) {
        let scene = u32::try_from(scene).unwrap_or(u32::MAX);
        if self.book.draft().movements().get(index) == Some(&scene) {
            return;
        }
        if self.book.draft_mut().set_movement(index, scene) {
            self.draft_started = Instant::now();
        }
    }

    /// "Adicionar movimento": the first sparse scene the look does not already use.
    pub(crate) fn add_movement(&mut self) {
        let used = self.book.draft().movements();
        let Some(scene) = patmos_backdrop::overlay_scenes()
            .into_iter()
            .find(|scene| !used.contains(scene))
        else {
            return;
        };
        if self.book.draft_mut().add_movement(scene) {
            self.draft_started = Instant::now();
            self.chosen_movement = self.book.draft().movements().len().saturating_sub(1);
        }
    }

    /// Removes an added movement; the first one stays.
    pub(crate) fn remove_movement(&mut self, index: usize) {
        if self.book.draft_mut().remove_movement(index) {
            self.draft_started = Instant::now();
            if self.chosen_movement > index {
                self.chosen_movement -= 1;
            }
            self.clamp_chosen();
        }
    }

    /// Camadas: pick which movement the sliders adjust. The draft stays as it is.
    pub(crate) fn choose_movement(&mut self, index: usize) {
        if index < self.book.draft().movements().len() {
            self.chosen_movement = index;
        }
    }

    pub(crate) fn chosen_movement(&self) -> usize {
        self.chosen_movement
            .min(self.book.draft().movements().len().saturating_sub(1))
    }

    fn clamp_chosen(&mut self) {
        self.chosen_movement = self.chosen_movement();
    }

    /// Strength of the chosen overlay. The base has none: it always reads as 1.
    pub(crate) fn layer_amount(&self) -> f32 {
        match self.chosen_overlay() {
            Some(overlay) => overlay.amount,
            None => 1.0,
        }
    }

    pub(crate) fn layer_zoom(&self) -> f32 {
        match self.chosen_overlay() {
            Some(overlay) => overlay.zoom,
            None => self.book.draft().zoom,
        }
    }

    pub(crate) fn layer_seed(&self) -> f32 {
        match self.chosen_overlay() {
            Some(overlay) => overlay.seed,
            None => self.book.draft().seed,
        }
    }

    /// The variation slider's thumb: a seed above 100 sits at the end.
    #[cfg(test)]
    pub(crate) fn slider_layer_seed(&self) -> f32 {
        self.layer_seed().clamp(0.0, 100.0)
    }

    pub(crate) fn layer_hue(&self) -> f32 {
        match self.chosen_overlay() {
            Some(overlay) => overlay.hue,
            None => self.book.draft().hue,
        }
    }

    pub(crate) fn layer_sat(&self) -> f32 {
        match self.chosen_overlay() {
            Some(overlay) => overlay.sat,
            None => self.book.draft().sat,
        }
    }

    /// Speed × of the chosen overlay. The base always reads as ×1.
    pub(crate) fn layer_speed(&self) -> u32 {
        match self.chosen_overlay() {
            Some(overlay) => overlay.speed,
            None => 1,
        }
    }

    fn chosen_overlay(&self) -> Option<&patmos_backdrop::Overlay> {
        let index = self.chosen_movement();
        if index == 0 {
            None
        } else {
            self.book.draft().overlays.get(index - 1)
        }
    }

    fn chosen_overlay_mut(&mut self) -> Option<&mut patmos_backdrop::Overlay> {
        let index = self.chosen_movement();
        if index == 0 {
            None
        } else {
            self.book.draft_mut().overlays.get_mut(index - 1)
        }
    }

    /// Strength of the chosen overlay. Ignored on the base.
    pub(crate) fn set_layer_amount(&mut self, value: f32) {
        if let Some(overlay) = self.chosen_overlay_mut() {
            overlay.amount = value.clamp(0.0, 1.0);
        }
    }

    pub(crate) fn set_layer_zoom(&mut self, value: f32) {
        let value = value.clamp(0.25, 4.0);
        if self.chosen_movement() == 0 {
            self.book.draft_mut().zoom = value;
        } else if let Some(overlay) = self.chosen_overlay_mut() {
            overlay.zoom = value;
        }
    }

    /// Variation 0–100. A seed above 100 stays until this is called.
    pub(crate) fn set_layer_seed(&mut self, value: f32) {
        let value = value.clamp(0.0, 100.0);
        if self.chosen_movement() == 0 {
            self.book.draft_mut().seed = value;
        } else if let Some(overlay) = self.chosen_overlay_mut() {
            overlay.seed = value;
        }
    }

    pub(crate) fn set_layer_hue(&mut self, value: f32) {
        let value = value.clamp(-180.0, 180.0);
        if self.chosen_movement() == 0 {
            self.book.draft_mut().hue = value;
        } else if let Some(overlay) = self.chosen_overlay_mut() {
            overlay.hue = value;
        }
    }

    pub(crate) fn set_layer_sat(&mut self, value: f32) {
        let value = value.clamp(0.0, 2.0);
        if self.chosen_movement() == 0 {
            self.book.draft_mut().sat = value;
        } else if let Some(overlay) = self.chosen_overlay_mut() {
            overlay.sat = value;
        }
    }

    /// Speed ×1 to ×4, whole numbers so the loop stays seamless. Ignored on the base.
    pub(crate) fn set_layer_speed(&mut self, value: f32) {
        let speed = value
            .round()
            .clamp(1.0, patmos_backdrop::MAX_OVERLAY_SPEED as f32) as u32;
        if let Some(overlay) = self.chosen_overlay_mut() {
            overlay.speed = speed;
        }
    }

    pub(crate) fn set_brightness(&mut self, value: f32) {
        self.book.draft_mut().brightness = value.clamp(0.0, 1.0);
    }

    /// Velocidade: seconds of one cycle. The draft clock moves so the picture stays
    /// on the same phase. Values outside the slider stay until this is called.
    /// Moving the slider clears a typed BPM.
    pub(crate) fn set_loop_seconds(&mut self, seconds: f32) {
        self.bpm_text.clear();
        self.tempo_bpm = None;
        self.apply_loop_seconds(seconds);
    }

    /// Same as [`Self::set_loop_seconds`], without clearing the typed BPM.
    fn apply_loop_seconds(&mut self, seconds: f32) {
        let seconds = seconds.clamp(LOOP_MIN, LOOP_MAX);
        let now = Instant::now();
        self.draft_started = keep_phase(
            self.draft_started,
            now,
            self.book.draft().loop_seconds,
            seconds,
        );
        self.book.draft_mut().loop_seconds = seconds;
    }

    pub(crate) fn bpm_text(&self) -> &str {
        &self.bpm_text
    }

    pub(crate) fn beats_text(&self) -> &str {
        &self.beats_text
    }

    pub(crate) fn type_bpm(&mut self, text: String) {
        self.bpm_text = text;
    }

    pub(crate) fn type_beats(&mut self, text: String) {
        self.beats_text = text;
    }

    /// Enter or leaving the BPM field: fold into 50–200 and set the loop.
    pub(crate) fn commit_bpm(&mut self) {
        let trimmed = self.bpm_text.trim();
        if trimmed.is_empty() {
            self.clear_typed_bpm();
            return;
        }
        let Ok(raw) = trimmed.parse::<f32>() else {
            self.bpm_text = self.tempo_bpm.map(tempo_text).unwrap_or_default();
            return;
        };
        let bpm = crate::beat::clamp_bpm(raw);
        self.tempo_bpm = Some(bpm);
        self.bpm_text = tempo_text(bpm);
        if self.beats_text.trim().is_empty() {
            self.cycle_beats = 4.0;
        }
        self.apply_tempo();
    }

    /// Enter or leaving the beats field: fit whole beats into 2–60 s when a BPM is set.
    pub(crate) fn commit_beats(&mut self) {
        let trimmed = self.beats_text.trim();
        if trimmed.is_empty() {
            if self.tempo_bpm.is_some() {
                self.cycle_beats = 4.0;
                self.apply_tempo();
            } else {
                self.beats_text.clear();
            }
            return;
        }
        let Some(raw) = trimmed.parse::<f32>().ok().filter(|raw| raw.is_finite()) else {
            self.beats_text = if self.tempo_bpm.is_some() {
                tempo_text(self.cycle_beats)
            } else {
                String::new()
            };
            return;
        };
        self.cycle_beats = raw.round().clamp(1.0, crate::beat::BEATS_MAX);
        if self.tempo_bpm.is_some() {
            self.apply_tempo();
        } else {
            self.beats_text = tempo_text(self.cycle_beats);
        }
    }

    fn apply_tempo(&mut self) {
        let Some(bpm) = self.tempo_bpm else {
            return;
        };
        let beats = crate::beat::fit_beats(self.cycle_beats, bpm, LOOP_MIN, LOOP_MAX);
        self.cycle_beats = beats;
        self.beats_text = tempo_text(beats);
        let seconds = (beats * 60.0 / bpm).clamp(LOOP_MIN, LOOP_MAX);
        self.apply_loop_seconds(seconds);
    }

    /// Drops the typed BPM and beats. The loop's seconds stay.
    pub(crate) fn clear_typed_bpm(&mut self) {
        self.bpm_text.clear();
        self.beats_text.clear();
        self.tempo_bpm = None;
        self.cycle_beats = 4.0;
    }

    /// "Tap = 1": the preview's cycle restarts now. The projector keeps its own phase.
    pub(crate) fn tap_preview(&mut self) {
        self.draft_started = Instant::now();
    }

    /// Kept for the speed tests of ticket 02: 0 is the slow end, 1 the fast end.
    #[cfg(test)]
    pub(crate) fn set_speed(&mut self, speed: f32) {
        let seconds = LOOP_MAX - speed.clamp(0.0, 1.0) * (LOOP_MAX - LOOP_MIN);
        self.set_loop_seconds(seconds);
    }

    pub(crate) fn loop_seconds(&self) -> f32 {
        self.book.draft().loop_seconds
    }

    /// The speed slider's thumb: a loop outside 2–60 s sits at the nearer end.
    #[cfg(test)]
    pub(crate) fn slider_loop_seconds(&self) -> f32 {
        self.book.draft().loop_seconds.clamp(LOOP_MIN, LOOP_MAX)
    }

    #[cfg(test)]
    pub(crate) fn speed(&self) -> f32 {
        let seconds = self.slider_loop_seconds();
        ((LOOP_MAX - seconds) / (LOOP_MAX - LOOP_MIN)).clamp(0.0, 1.0)
    }

    pub(crate) fn set_vignette(&mut self, value: f32) {
        self.book.draft_mut().vignette = value.clamp(0.0, 1.0);
    }

    pub(crate) fn set_grain(&mut self, value: f32) {
        self.book.draft_mut().grain = value.clamp(0.0, 8.0);
    }

    pub(crate) fn editor_tab(&self) -> EditorTab {
        self.editor_tab
    }

    pub(crate) fn set_editor_tab(&mut self, tab: EditorTab) {
        self.editor_tab = tab;
        if !matches!(tab, EditorTab::Cores | EditorTab::Colours) {
            self.picker = None;
        }
    }

    pub(crate) fn lyrics(&self) -> bool {
        self.lyrics
    }

    pub(crate) fn set_lyrics(&mut self, on: bool) {
        self.lyrics = on;
    }

    /// "Salvar como novo": the draft becomes a new look, which the panel then works on.
    pub(crate) fn save_as_new(&mut self, stored_name: &str) {
        let id = self.book.save_as_new(stored_name);
        self.reveal(id);
    }

    /// "Salvar" can write over the look the editor opened: a saved look, not a stock one.
    pub(crate) fn can_overwrite(&self) -> bool {
        self.selected
            .is_some_and(|id| self.book.entry(id).is_some() && !self.book.is_stock(id))
    }

    /// "Salvar": the draft replaces the opened look. A typed name renames it.
    pub(crate) fn overwrite(&mut self, stored_name: &str) -> bool {
        let Some(id) = self.selected.filter(|_| self.can_overwrite()) else {
            return false;
        };
        if !self.book.overwrite(id, stored_name) {
            return false;
        }
        self.reveal(id);
        true
    }

    /// The library's page saves as it goes. A saved look is written over; a shipped one, which
    /// never changes, gets a copy called `copy_name` that takes the later changes. The wall
    /// keeps its own copy, so nothing on air changes. True when the book changed.
    pub(crate) fn keep(&mut self, copy_name: &str) -> bool {
        if !self.editing || !(self.changed() || self.typed_name.is_some()) {
            return false;
        }
        let typed = self.typed_name.clone().unwrap_or_default();
        if self.overwrite(&typed) {
            return true;
        }
        // The book holds one of each picture: "save as new" of one it has would select that
        // entry, and the next change would write over it. So it waits until this one differs.
        if !self.changed() || self.holds_the_picture() {
            return false;
        }
        self.save_as_new(copy_name);
        true
    }

    fn holds_the_picture(&self) -> bool {
        let print = fingerprint(&self.book.draft().clone().sanitized());
        self.book
            .entries()
            .iter()
            .any(|entry| fingerprint(&entry.recipe) == print)
    }

    /// The editor draft as it is now, so "Desfazer" can put it back after a discard.
    pub(crate) fn capture_editor(&self) -> EditorCapture {
        EditorCapture {
            recipe: self.book.draft().clone(),
            typed_name: self.typed_name.clone(),
            selected: self.selected,
            tab: self.editor_tab,
            movement: self.chosen_movement,
        }
    }

    /// Puts a discarded draft back and opens the editor on it.
    pub(crate) fn restore_editor(&mut self, capture: EditorCapture) {
        if let Some(id) = capture.selected {
            self.open_editor(Some(id));
        } else {
            self.new_background();
        }
        *self.book.draft_mut() = capture.recipe;
        self.typed_name = capture.typed_name;
        self.set_editor_tab(capture.tab);
        self.choose_movement(capture.movement);
        self.draft_started = Instant::now();
    }

    /// The editor sheet closed without saving: the draft goes back to the opened look (or to
    /// the look on the projector, for a new one) and nothing typed is kept.
    pub(crate) fn discard_editor(&mut self) {
        self.editing = false;
        self.chosen_movement = 0;
        self.other = None;
        self.picker = None;
        self.close_modelos();
        self.history.clear();
        let back = self.selected.or_else(|| self.book.live_id());
        match back {
            Some(id) => {
                self.select(id);
            }
            None => self.typed_name = None,
        }
    }

    /// The look on the projector, or the one that would be if the layer were on.
    pub(crate) fn live_id(&self) -> Option<u64> {
        self.book.live_id()
    }

    /// Copy the draft onto the projector, turn the layer on, and remember the picture.
    pub(crate) fn put_live(&mut self, stored_name: &str) {
        self.on = true;
        self.output_wake = true;
        let old_scenes = self.book.live().movements();
        let old_loop = self.book.live().loop_seconds;
        let id = self.book.put_live(stored_name);
        if old_scenes == self.book.live().movements() {
            // Frozen: the held instant is "now", so the held frame does not move.
            let now = self.live_held.unwrap_or_else(Instant::now);
            self.live_started = keep_phase(
                self.live_started,
                now,
                old_loop,
                self.book.live().loop_seconds,
            );
        }
        self.reveal(id);
    }

    pub(crate) fn toggle_favorite(&mut self, id: u64) {
        self.book.toggle_favorite(id);
    }

    /// The editor on the draft (from the quick panel), or on `id` (from a tile's menu).
    pub(crate) fn open_editor(&mut self, id: Option<u64>) {
        if let Some(id) = id
            && !self.select(id)
        {
            return;
        }
        self.editing = true;
        self.editor_tab = EditorTab::Start;
        self.name_edit = None;
        self.chosen_movement = 0;
        self.lyrics = false;
        self.picker = None;
        self.close_modelos();
        self.history.clear();
        self.clear_typed_bpm();
    }

    /// "Novo fundo…": the editor on the default recipe, with no name.
    pub(crate) fn new_background(&mut self) {
        self.book.new_draft();
        self.selected = None;
        self.typed_name = None;
        self.draft_started = Instant::now();
        self.editing = true;
        self.editor_tab = EditorTab::Start;
        self.name_edit = None;
        self.chosen_movement = 0;
        self.lyrics = false;
        self.picker = None;
        self.close_modelos();
        self.history.clear();
        self.clear_typed_bpm();
    }

    /// "Variação": the editor on a new fundo that starts as `id`.
    pub(crate) fn vary_look(&mut self, id: u64) -> bool {
        if self.book.entry(id).is_none() {
            return false;
        }
        self.new_background();
        self.book.vary(id)
    }

    /// "Fundos": back to the grid. The draft's changes stay in the quick panel.
    pub(crate) fn close_editor(&mut self) {
        self.editing = false;
        self.picker = None;
        self.close_modelos();
    }

    pub(crate) fn modelos_open(&self) -> bool {
        self.modelos
    }

    pub(crate) fn modelos_search(&self) -> &str {
        &self.modelos_search
    }

    pub(crate) fn keep_colours(&self) -> bool {
        self.keep_colours
    }

    /// "Modelos…": the ready looks replace the editor body. A typed BPM is cleared.
    pub(crate) fn open_modelos(&mut self) {
        self.modelos = true;
        self.picker = None;
        self.clear_typed_bpm();
    }

    pub(crate) fn close_modelos(&mut self) {
        self.modelos = false;
        self.modelos_visible.clear();
        self.modelo_queue.see(&[]);
    }

    pub(crate) fn set_modelos_search(&mut self, text: String) {
        self.modelos_search = text;
    }

    pub(crate) fn set_keep_colours(&mut self, on: bool) {
        self.keep_colours = on;
    }

    /// Visible tiles this frame, as indices into [`patmos_backdrop::presets`].
    pub(crate) fn see_modelos(&mut self, indices: &[usize]) {
        let prints: Vec<String> = indices
            .iter()
            .filter_map(|index| {
                patmos_backdrop::presets()
                    .get(*index)
                    .map(|preset| fingerprint(&preset.recipe()))
            })
            .collect();
        self.modelos_visible = prints.clone();
        self.modelo_queue.see(&prints);
    }

    /// Ask `Stills` for the next visible tile, one at a time.
    pub(crate) fn ask_modelo_stills(&mut self) {
        if let Some(print) = self.modelo_queue.in_flight().map(str::to_owned)
            && self.stills.have_print(&print)
        {
            self.modelo_queue.finish(&print);
        }
        let Some(print) = self.modelo_queue.next_ask() else {
            return;
        };
        if let Some(preset) = patmos_backdrop::presets()
            .iter()
            .find(|preset| fingerprint(&preset.recipe()) == print)
        {
            self.stills.request(&preset.recipe());
        }
    }

    pub(crate) fn modelo_picture(&mut self, recipe: &Recipe) -> Option<egui::TextureHandle> {
        self.stills.have(recipe)
    }

    /// "Sortear": a random look in the draft, within calm limits. The projector stays.
    pub(crate) fn sortear(&mut self, seed: u64) {
        let mut draw = patmos_backdrop::SeededRng::new(seed);
        let [movement, colours, settings] = self.locks;
        let locks = patmos_backdrop::Locks {
            movement,
            colours,
            settings,
        };
        if locks.all() {
            return;
        }
        patmos_backdrop::randomize(self.book.draft_mut(), locks, &mut draw);
        self.chosen_movement = 0;
        self.clear_typed_bpm();
    }

    pub(crate) fn locks(&self) -> [bool; 3] {
        self.locks
    }

    pub(crate) fn set_lock(&mut self, group: usize, on: bool) {
        if let Some(lock) = self.locks.get_mut(group) {
            *lock = on;
        }
    }

    /// Apply look `index` to the draft. The projector stays.
    pub(crate) fn apply_modelo(&mut self, index: usize) {
        let Some(preset) = patmos_backdrop::presets().get(index) else {
            return;
        };
        let keep = self.keep_colours.then(|| self.book.draft().colors.clone());
        let loop_seconds = self.book.draft().loop_seconds;
        let grain = self.book.draft().grain;
        let mut recipe = preset.recipe();
        recipe.loop_seconds = loop_seconds;
        recipe.grain = grain;
        if let Some(colours) = keep {
            recipe.colors = colours;
        }
        *self.book.draft_mut() = recipe;
        self.chosen_movement = 0;
        self.clear_typed_bpm();
        self.close_modelos();
    }

    pub(crate) fn draft_snapshot(&self) -> DraftSnapshot {
        DraftSnapshot {
            recipe: self.book.draft().clone(),
            typed_name: self.typed_name.clone(),
        }
    }

    /// Keeps `before` for "Desfazer" when the draft or its name changed since. Changes in a
    /// row of the same `group` are one step.
    pub(crate) fn keep_change(&mut self, before: DraftSnapshot, group: Option<ChangeGroup>) {
        if before.recipe == *self.book.draft() && before.typed_name == self.typed_name {
            return;
        }
        if group.is_none() || group != self.change_group {
            self.history.push(before);
            if self.history.len() > HISTORY_CAP {
                self.history.remove(0);
            }
        }
        self.change_group = group;
    }

    /// The control was let go: its next change is a new step.
    pub(crate) fn end_change_group(&mut self) {
        self.change_group = None;
    }

    pub(crate) fn chosen_layer(&self) -> usize {
        self.chosen_movement
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Gives back the draft from before the last change. False when there is nothing to undo.
    pub(crate) fn undo_draft(&mut self) -> bool {
        self.change_group = None;
        while let Some(step) = self.history.pop() {
            // A change that was cancelled left a step equal to what is shown.
            if step.recipe == *self.book.draft() && step.typed_name == self.typed_name {
                continue;
            }
            let layers = step.recipe.movements().len();
            *self.book.draft_mut() = step.recipe;
            self.typed_name = step.typed_name;
            self.chosen_movement = self.chosen_movement.min(layers.saturating_sub(1));
            self.clear_typed_bpm();
            return true;
        }
        false
    }

    pub(crate) fn name_edit(&self) -> Option<&str> {
        self.name_edit.as_deref()
    }

    pub(crate) fn set_name_edit(&mut self, text: Option<String>) {
        self.name_edit = text;
    }

    /// The picture of a style on the first screen, asked for unless the colour is still being
    /// picked: every step of a drag would be a new picture.
    pub(crate) fn style_picture(&mut self, recipe: &Recipe) -> Option<egui::TextureHandle> {
        if self.picker.is_none() {
            self.stills.request(recipe);
        }
        self.stills.have(recipe)
    }

    pub(crate) fn kept_at(&self, id: u64) -> Option<(usize, patmos_backdrop::Entry)> {
        self.book.position(id)
    }

    pub(crate) fn restore_look(&mut self, at: usize, entry: patmos_backdrop::Entry) -> bool {
        self.book.restore(at, entry)
    }

    pub(crate) fn can_rename(&self, id: u64) -> bool {
        self.book.entry(id).is_some() && !self.book.is_stock(id)
    }

    pub(crate) fn rename(&mut self, id: u64, name: &str) {
        self.book.rename(id, name);
    }

    pub(crate) fn can_delete(&self, id: u64) -> bool {
        self.book.entry(id).is_some() && self.book.live_id() != Some(id)
    }

    pub(crate) fn ask_delete(&mut self, id: u64) {
        if self.can_delete(id) {
            self.deleting = Some(id);
        }
    }

    pub(crate) fn answer_delete(&mut self, confirm: bool) {
        let Some(id) = self.deleting.take() else {
            return;
        };
        if confirm && self.book.remove(id) && self.selected == Some(id) {
            match self.book.live_id() {
                Some(live) => {
                    self.select(live);
                }
                None => self.selected = None,
            }
        }
    }

    /// Snapshot a look for an export: `id`, or the draft. `false` while one is running.
    pub(crate) fn arm_export(&mut self, id: Option<u64>) -> bool {
        if self.export_rx.is_some() {
            return false;
        }
        let picked = match id {
            Some(id) => self
                .book
                .entry(id)
                .map(|entry| (entry.recipe.clone(), entry.name.clone())),
            None => Some((self.book.draft().clone(), self.book.draft_name().to_owned())),
        };
        self.armed = picked;
        if self.armed.is_some() {
            self.export_card = true;
        }
        self.armed.is_some()
    }

    /// The stored name of the armed look, for the file name.
    pub(crate) fn armed_name(&self) -> Option<&str> {
        self.armed.as_ref().map(|(_, name)| name.as_str())
    }

    /// The name the file dialog shows. A translated look name, not the stored key.
    pub(crate) fn set_armed_name(&mut self, name: String) {
        if let Some((_, stored)) = &mut self.armed {
            *stored = name;
        }
    }

    /// Start the encode of the armed look at `path`. `None` is the operator cancelling.
    pub(crate) fn start_export(&mut self, path: Option<PathBuf>, projector: Option<[u32; 2]>) {
        let Some(path) = path else {
            return;
        };
        self.export_card = false;
        let armed = self.armed.take();
        let Some((recipe, _)) = armed else {
            return;
        };
        let options = self.export_options(projector);
        let path = with_export_extension(path, options.format);
        self.export_path = Some(path.clone());
        let (tx, rx) = mpsc::channel();
        let progress = tx.clone();
        let spawned = std::thread::Builder::new()
            .name("patmos-backdrop-export".to_owned())
            .spawn(move || {
                let result =
                    patmos_backdrop::export_video(&recipe, &path, options, |done, total| {
                        let _ = progress.send(ExportMsg::Progress(done, total));
                    });
                let _ = match result {
                    Ok(()) => tx.send(ExportMsg::Finished(
                        patmos_library::sha256_hex(&path)
                            .inspect_err(|err| log::warn!("exported video: {err}"))
                            .ok(),
                    )),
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

    #[cfg(test)]
    pub(crate) fn set_exported(&mut self, digest: String) {
        self.exported = Some(digest);
    }

    /// The digest of a video that has just been exported.
    pub(crate) fn take_exported(&mut self) -> Option<String> {
        self.exported.take()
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
                Ok(ExportMsg::Finished(digest)) => {
                    self.exported = digest;
                    self.export_status = ExportStatus::Done;
                    self.export_rx = None;
                    self.reveal_export = self.export_path.is_some();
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

    /// `id` became the selected look; a filter that hides it gives way to "Todos".
    fn reveal(&mut self, id: u64) {
        self.selected = Some(id);
        self.typed_name = None;
        if let Some(entry) = self.book.entry(id)
            && !self.keeps(entry)
        {
            self.filter = FILTER_ALL;
        }
    }
}

/// Ask the stills thread for a look by its fingerprint; it answers with a finished egui image.
type StillsWorker = (
    Sender<(String, Recipe)>,
    Receiver<(String, egui::ColorImage)>,
);

/// Still pictures of the tiles, rendered once per look on a thread of their own.
///
/// A tile that has no picture yet (or a machine whose GPU cannot render off screen) shows a
/// gradient of its two colours instead.
#[derive(Default)]
pub(crate) struct Stills {
    textures: HashMap<String, egui::TextureHandle>,
    asked: HashSet<String>,
    worker: Option<StillsWorker>,
}

impl Stills {
    /// The picture of `recipe`, or `None` while it is being rendered.
    pub(crate) fn get(&mut self, recipe: &Recipe) -> Option<egui::TextureHandle> {
        if let Some(texture) = self.have(recipe) {
            return Some(texture);
        }
        self.request(recipe);
        None
    }

    /// The picture if it is already rendered. Does not ask.
    pub(crate) fn have(&self, recipe: &Recipe) -> Option<egui::TextureHandle> {
        self.textures.get(&fingerprint(recipe)).cloned()
    }

    pub(crate) fn have_print(&self, print: &str) -> bool {
        self.textures.contains_key(print)
    }

    /// Ask for `recipe` if it has not been asked yet. Unit tests have no GPU to spare.
    pub(crate) fn request(&mut self, recipe: &Recipe) {
        if cfg!(test) {
            return;
        }
        let print = fingerprint(recipe);
        if self.textures.contains_key(&print) {
            return;
        }
        if self.asked.insert(print.clone()) {
            let (ask, _) = self.worker.get_or_insert_with(spawn_stills);
            let _ = ask.send((print, recipe.clone()));
        }
    }

    /// Turn finished renders into textures. `true` when one arrived, so the page repaints.
    pub(crate) fn poll(&mut self, ctx: &egui::Context) -> bool {
        let Some((_, done)) = &self.worker else {
            return false;
        };
        let mut arrived = false;
        while let Ok((print, image)) = done.try_recv() {
            let texture = ctx.load_texture(
                format!("backdrop-still-{}", self.textures.len()),
                image,
                egui::TextureOptions::LINEAR,
            );
            self.textures.insert(print, texture);
            arrived = true;
        }
        arrived
    }
}

/// Visible stills, asked one at a time. A tile that scrolled away is not asked.
#[derive(Default)]
pub(crate) struct StillQueue {
    visible: Vec<String>,
    asked: HashSet<String>,
    done: HashSet<String>,
    in_flight: Option<String>,
}

impl StillQueue {
    pub(crate) fn see(&mut self, prints: &[String]) {
        self.visible = prints.to_vec();
    }

    pub(crate) fn in_flight(&self) -> Option<&str> {
        self.in_flight.as_deref()
    }

    /// The next visible print that has not been asked, if nothing is in flight.
    pub(crate) fn next_ask(&mut self) -> Option<String> {
        if self.in_flight.is_some() {
            return None;
        }
        let next = self
            .visible
            .iter()
            .find(|print| !self.done.contains(*print) && !self.asked.contains(*print))?;
        let print = next.clone();
        self.asked.insert(print.clone());
        self.in_flight = Some(print.clone());
        Some(print)
    }

    pub(crate) fn finish(&mut self, print: &str) {
        self.done.insert(print.to_owned());
        if self.in_flight.as_deref() == Some(print) {
            self.in_flight = None;
        }
    }
}

fn spawn_stills() -> StillsWorker {
    let (ask, asked) = mpsc::channel::<(String, Recipe)>();
    let (send, done) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("patmos-backdrop-stills".to_owned())
        .spawn(move || {
            let renderer = match patmos_backdrop::Stills::new() {
                Ok(renderer) => renderer,
                Err(err) => {
                    log::warn!("backdrop stills: {err}");
                    return;
                }
            };
            while let Ok((print, recipe)) = asked.recv() {
                match renderer.render(&recipe) {
                    Ok(pixels) => {
                        let image = crate::background::color_image(
                            patmos_backdrop::Stills::WIDTH,
                            patmos_backdrop::Stills::HEIGHT,
                            &pixels,
                        );
                        if send.send((print, image)).is_err() {
                            return;
                        }
                    }
                    Err(err) => log::warn!("backdrop still: {err}"),
                }
            }
        });
    if let Err(err) = spawned {
        log::warn!("backdrop stills thread: {err}");
    }
    (ask, done)
}

fn export_failure(err: &ExportError) -> &'static str {
    match err {
        ExportError::NoFfmpeg(_) => "plugins-export-no-ffmpeg",
        ExportError::TooLarge { .. } => "plugins-export-too-large",
        ExportError::Gpu(_) | ExportError::Encode(_) => "plugins-export-failed",
    }
}

fn load_export_choices(library: &Library) -> ExportChoices {
    library
        .setting(KEY_EXPORT)
        .ok()
        .flatten()
        .and_then(|json| serde_json::from_str::<ExportChoices>(&json).ok())
        .unwrap_or_default()
        .cleaned()
}

/// `text` is a colour "#rrggbb" (the "#" may be left out).
pub(crate) fn is_hex(text: &str) -> bool {
    normalize_hex(text).is_some()
}

fn normalize_hex(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{hex}").to_ascii_lowercase())
}

/// A file name whose extension follows `format`.
pub(crate) fn export_file_name_for(name: &str, format: patmos_backdrop::ExportFormat) -> String {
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
    format!("{stem}.{}", format.extension())
}

/// The path the encode writes. A name without the format's extension gets it added at the end:
/// replacing what follows the last dot would turn "Louvor 2.5" into another file, "Louvor 2".
pub(crate) fn with_export_extension(
    path: PathBuf,
    format: patmos_backdrop::ExportFormat,
) -> PathBuf {
    let extension = format.extension();
    if path
        .extension()
        .is_some_and(|typed| typed.eq_ignore_ascii_case(extension))
    {
        return path;
    }
    let named = |suffix: &str| {
        let mut name = path.clone().into_os_string();
        name.push(suffix);
        name.push(".");
        name.push(extension);
        PathBuf::from(name)
    };
    // The dialog asked about replacing the name as typed, not this one: never write over it.
    let mut target = named("");
    let mut copy = 2;
    while target.exists() {
        target = named(&format!(" ({copy})"));
        copy += 1;
    }
    target
}

/// A BPM or beat count as the field shows it: whole numbers without a decimal.
fn tempo_text(value: f32) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i32)
    } else {
        format!("{value:.1}")
    }
}

/// Move `started` so the phase at `now` stays the same after the loop length changes.
fn keep_phase(started: Instant, now: Instant, old_loop: f32, new_loop: f32) -> Instant {
    let elapsed = now.saturating_duration_since(started).as_secs_f32();
    let phase = patmos_backdrop::phase(elapsed, old_loop);
    let loop_seconds = new_loop.max(patmos_backdrop::MIN_LOOP_SECONDS);
    let kept = Duration::from_secs_f32(phase * loop_seconds);
    now.checked_sub(kept).unwrap_or(now)
}

/// A show state whose background layer is on. That is the picture this plugin replaces, unless
/// the song has a background of its own.
pub(crate) fn shows_lyrics(state: &OutputState) -> bool {
    matches!(
        state,
        OutputState::Show {
            background: Some(key),
            ..
        } if !key.is_own()
    )
}

/// The live picture, cheap enough to hand to the output window for one frame.
#[derive(Clone, PartialEq)]
pub(crate) struct Picture {
    /// The looks items wear as their own, by id.
    looks: Vec<(u64, Recipe)>,
    on: bool,
    recipe: Recipe,
    started: Instant,
    held: Option<Instant>,
}

/// Which backdrop a surface paints. `ready` is whether the engine that draws that surface
/// can draw `wanted`. Until it can, the previous picture stays: the last look, or the
/// background that was there with the layer off. The words are not in this picture.
pub(crate) fn choose_shown(wanted: &Picture, held: &Picture, ready: bool) -> Picture {
    if !wanted.on || ready {
        wanted.clone()
    } else {
        Picture {
            looks: wanted.looks.clone(),
            ..held.clone()
        }
    }
}

/// The backdrop one surface last painted, held while a new look's shader compiles.
pub(crate) struct Shown {
    held: Picture,
    waiting_since: Option<Instant>,
    logged_late: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            held: Picture::off(),
            waiting_since: None,
            logged_late: false,
        }
    }
}

impl Shown {
    /// The picture this surface paints now. Asks `engine` for a look that is not ready.
    /// `None` means there is no GPU yet: paint `wanted`, as the tests do.
    pub(crate) fn choose(
        &mut self,
        wanted: &Picture,
        engine: Option<&patmos_backdrop::Engine>,
    ) -> Picture {
        if let Some(engine) = engine {
            for (_, recipe) in &wanted.looks {
                engine.ask(recipe);
            }
        }
        let ready = match engine {
            None => true,
            Some(_) if !wanted.on() => true,
            Some(engine) => {
                if engine.ready(wanted.recipe()) {
                    true
                } else {
                    engine.ask(wanted.recipe());
                    false
                }
            }
        };
        if wanted.on() && !ready {
            if self.waiting_since.is_none() {
                self.waiting_since = Some(Instant::now());
                log::info!(
                    "fundo animado: waiting for the shader; keeping the previous background"
                );
            } else if !self.logged_late
                && self
                    .waiting_since
                    .is_some_and(|since| since.elapsed() >= Duration::from_secs(2))
            {
                log::warn!("fundo animado shader is not ready; keeping the previous background");
                self.logged_late = true;
            }
        } else {
            self.waiting_since = None;
            self.logged_late = false;
        }
        let chosen = choose_shown(wanted, &self.held, ready);
        self.held = chosen.clone();
        chosen
    }

    pub(crate) fn waiting(&self) -> bool {
        self.waiting_since.is_some()
    }
}

/// The engine in `gpu`'s renderer, if this window has one.
pub(crate) fn with_engine<R>(
    gpu: &egui_wgpu::RenderState,
    body: impl FnOnce(Option<&patmos_backdrop::Engine>) -> R,
) -> R {
    let renderer = gpu.renderer.read();
    body(renderer.callback_resources.get::<patmos_backdrop::Engine>())
}

impl State {
    /// True while `picture` is the one [`Self::picture`] would build.
    pub(crate) fn is_picture(&self, picture: &Picture) -> bool {
        let Picture {
            looks,
            on,
            recipe,
            started,
            held,
        } = picture;
        *on == self.on
            && *started == self.live_started
            && *held == self.live_held
            && recipe == self.book.live()
            && looks
                .iter()
                .map(|(id, recipe)| (*id, recipe))
                .eq(self.worn_looks())
    }

    pub(crate) fn picture(&self) -> Picture {
        Picture {
            looks: self
                .worn_looks()
                .map(|(id, recipe)| (id, recipe.clone()))
                .collect(),
            on: self.on,
            recipe: self.book.live().clone(),
            started: self.live_started,
            held: self.live_held,
        }
    }

    fn worn_looks(&self) -> impl Iterator<Item = (u64, &Recipe)> {
        self.worn
            .iter()
            .filter_map(|id| Some((*id, &self.book.entry(*id)?.recipe)))
    }

    /// The looks items wear as their own. Ids that name no look are left out of the picture.
    pub(crate) fn wear(&mut self, mut looks: Vec<u64>) {
        looks.sort_unstable();
        looks.dedup();
        if self.worn != looks {
            self.worn = looks;
            self.output_wake = true;
        }
    }

    pub(crate) fn has_look(&self, id: u64) -> bool {
        self.book.entry(id).is_some()
    }
}

impl Picture {
    pub(crate) fn off() -> Self {
        Self {
            looks: Vec::new(),
            on: false,
            recipe: Recipe::default(),
            started: Instant::now(),
            held: None,
        }
    }

    pub(crate) fn on(&self) -> bool {
        self.on
    }

    pub(crate) fn recipe(&self) -> &Recipe {
        &self.recipe
    }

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
                drawn: Mutex::new(None),
            },
        ),
    ));
}

struct Draw {
    uniforms: patmos_backdrop::Uniforms,
    drawn: Mutex<Option<patmos_backdrop::Drawn>>,
}

impl CallbackTrait for Draw {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(engine) = resources.get::<patmos_backdrop::Engine>() else {
            return Vec::new();
        };
        let drawn = engine.prepare(queue, encoder, &self.uniforms);
        *self.drawn.lock().unwrap_or_else(PoisonError::into_inner) = Some(drawn);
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
        if let Some(drawn) = &*self.drawn.lock().unwrap_or_else(PoisonError::into_inner) {
            engine.draw(pass, drawn);
        }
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
    body: impl FnOnce(crate::output::Generated<'_>) -> R,
) -> R {
    let sample = picture.sample(now);
    let at = picture.held.unwrap_or(now);
    let paint = |painter: &egui::Painter, rect: egui::Rect, key: BackgroundKey, opacity: f32| {
        if let Some(id) = key.look_id() {
            let worn = picture.looks.iter().find(|(look, _)| *look == id);
            if let Some((_, recipe)) = worn {
                paint_at(painter, rect, recipe, picture.started, at, opacity);
            }
            return worn.is_some();
        }
        match &sample {
            Some(sample) if !key.is_own() => {
                sample.paint(painter, rect, opacity);
                true
            }
            _ => false,
        }
    };
    let painter = (sample.is_some() || !picture.looks.is_empty()).then_some(&paint as _);
    body(painter)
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
        assert!(
            !loaded.on,
            "the look is kept, but it is not on again by itself"
        );
        assert!((loaded.book.live().brightness - 0.12).abs() < 1e-5);
    }

    fn fresh() -> State {
        State::load(&Library::open_in_memory().expect("library"))
    }

    fn id_named(state: &State, name: &str) -> u64 {
        state
            .book
            .entries()
            .iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.id)
            .expect(name)
    }

    #[test]
    fn a_click_on_a_tile_puts_it_live_and_desligar_keeps_the_selection() {
        let mut state = fresh();
        let silk = id_named(&state, "look:silk");
        assert!(state.click_tile(silk));
        assert!(state.on);
        assert_eq!(state.book.live_id(), Some(silk));
        assert_eq!(state.selected(), Some(silk));
        assert!(state.live_and_unchanged());
        state.set_on(false);
        assert!(!state.on);
        assert_eq!(state.selected(), Some(silk));
        assert!(state.tiles().iter().all(|tile| !tile.live));
        assert!(!state.click_tile(999));
    }

    #[test]
    fn each_filter_keeps_the_right_looks() {
        let mut state = fresh();
        let all = state.tiles().len();
        assert_eq!(all, patmos_backdrop::LOOKS.len());
        state.set_filter(FILTER_FAVORITES);
        assert!(state.tiles().is_empty());
        let silk = id_named(&state, "look:silk");
        state.toggle_favorite(silk);
        let favourites: Vec<u64> = state.tiles().iter().map(|tile| tile.id).collect();
        assert_eq!(favourites, [silk]);
        state.set_filter(2 + Family::Gold.index());
        let gold: Vec<String> = state
            .tiles()
            .into_iter()
            .map(|tile| tile.stored_name)
            .collect();
        assert_eq!(gold, ["look:rays", "look:embers", "look:dawn"]);
        state.set_filter(99);
        assert_eq!(state.filter(), FILTERS - 1);
    }

    #[test]
    fn a_light_swatch_then_usar_agora_adds_one_variation_and_leaves_the_original() {
        let mut state = fresh();
        let rays = id_named(&state, "look:rays");
        state.click_tile(rays);
        let original = state.book.entry(rays).expect("rays").recipe.clone();
        let before = state.book.entries().len();
        assert!(!state.changed());
        state.pick(Slot::Light, 3);
        assert!(state.changed());
        assert_eq!(state.swatch(Slot::Light), Some(3));
        assert_eq!(state.book.live(), &original, "the preview does not go live");
        let name = format!("Raios de luz · {}", state.light_word(false));
        assert_eq!(name, "Raios de luz · roxo");
        state.put_live(&name);
        assert_eq!(state.book.entry(rays).expect("rays").recipe, original);
        assert_eq!(state.book.entries().len(), before + 1);
        let variation = id_named(&state, "Raios de luz · roxo");
        assert_eq!(state.book.live_id(), Some(variation));
        assert_eq!(state.selected(), Some(variation));
        assert!(state.live_and_unchanged());
        // The same picture again is the same entry.
        state.click_tile(rays);
        state.pick(Slot::Light, 3);
        state.put_live(&name);
        assert_eq!(state.book.entries().len(), before + 1);
    }

    #[test]
    fn choosing_another_tile_drops_the_swatch_changes() {
        let mut state = fresh();
        let rays = id_named(&state, "look:rays");
        let silk = id_named(&state, "look:silk");
        state.click_tile(rays);
        state.pick(Slot::Field, 6);
        assert!(state.changed());
        state.click_tile(silk);
        assert!(!state.changed());
        assert_eq!(state.draft(), &state.book.entry(silk).expect("silk").recipe);
    }

    #[test]
    fn outra_takes_a_hex_colour_and_keeps_asking_on_a_bad_one() {
        let mut state = fresh();
        state.ask_other(Slot::Light);
        state.type_other("blue".to_owned());
        state.answer_other(true);
        assert!(state.other().is_some(), "still asking");
        state.type_other("#7A40F0".to_owned());
        state.answer_other(true);
        assert!(state.other().is_none());
        assert_eq!(state.draft().colors[1], "#7a40f0");
        assert_eq!(state.swatch(Slot::Light), None);
        assert_eq!(state.light_word(true), "purple");
        state.ask_other(Slot::Field);
        state.answer_other(false);
        assert!(state.other().is_none());
    }

    #[test]
    fn favorite_and_export_act_on_the_menus_look_and_delete_asks_first() {
        let mut state = fresh();
        let rays = id_named(&state, "look:rays");
        let silk = id_named(&state, "look:silk");
        state.click_tile(rays);
        state.toggle_favorite(silk);
        assert!(state.book.entry(silk).expect("silk").favorite);
        assert!(!state.book.entry(rays).expect("rays").favorite);
        assert!(state.arm_export(Some(silk)));
        assert_eq!(state.armed_name(), Some("look:silk"));
        state.start_export(None, None);
        state.ask_delete(rays);
        assert_eq!(state.deleting(), None, "the live look cannot be deleted");
        state.ask_delete(silk);
        state.answer_delete(false);
        assert!(state.book.entry(silk).is_some());
        state.ask_delete(silk);
        state.answer_delete(true);
        assert!(state.book.entry(silk).is_none());
        assert_eq!(state.selected(), Some(rays));
    }

    #[test]
    fn sample_lyrics_stay_in_memory_and_leave_the_look_alone() {
        let mut state = fresh();
        state.open_editor(None);
        assert!(!state.lyrics(), "the switch is off at first");
        let draft = state.draft().clone();
        let live = state.book.live().clone();
        state.set_lyrics(true);
        assert!(state.lyrics());
        assert_eq!(state.draft(), &draft);
        assert_eq!(state.book.live(), &live);
        state.close_editor();
        state.open_editor(None);
        assert!(!state.lyrics(), "opening the editor turns the switch off");
    }

    #[test]
    fn the_editor_saves_without_the_projector_and_novo_fundo_starts_from_the_default() {
        let mut state = fresh();
        let rays = id_named(&state, "look:rays");
        state.click_tile(rays);
        let live = state.book.live().clone();
        state.pick(Slot::Light, 3);
        state.open_editor(None);
        assert!(state.editing());
        state.set_brightness(0.2);
        state.set_speed(1.0);
        assert!((state.draft().loop_seconds - LOOP_MIN).abs() < 1e-4);
        assert!((state.speed() - 1.0).abs() < 1e-4);
        assert!((LOOP_MIN - 2.0).abs() < 1e-4);
        state.close_editor();
        assert!(!state.editing());
        assert!(state.changed(), "Fundos keeps the changes");
        assert_eq!(state.swatch(Slot::Light), Some(3));
        state.open_editor(None);
        state.save_as_new("Noite roxa");
        assert_eq!(state.book.live(), &live, "Salvar leaves the projector");
        let saved = id_named(&state, "Noite roxa");
        assert_eq!(state.selected(), Some(saved));
        state.new_background();
        assert_eq!(state.draft(), &Recipe::default());
        assert_eq!(state.selected(), None);
        assert!(state.changed());
        state.put_live("");
        assert_eq!(state.book.live(), &Recipe::default().sanitized());
    }

    #[test]
    fn salvar_writes_over_a_saved_look_only_and_closing_keeps_nothing() {
        let mut state = State::load(&Library::open_in_memory().expect("library"));
        let rays = id_named(&state, "look:rays");
        state.open_editor(Some(rays));
        assert!(!state.can_overwrite(), "a stock look is read-only");
        state.set_brightness(0.23);
        assert!(!state.overwrite(""));
        state.save_as_new("Minha");
        let mine = id_named(&state, "Minha");
        assert_eq!(state.selected(), Some(mine));
        assert!(state.can_overwrite());
        let count = state.look_count();
        state.set_brightness(0.64);
        assert!(state.overwrite(""));
        assert_eq!(state.look_count(), count, "Salvar adds no look");
        assert!((state.book.entry(mine).unwrap().recipe.brightness - 0.64).abs() < 1e-6);
        // Closing the sheet drops what was not saved.
        state.open_editor(Some(mine));
        state.set_brightness(0.9);
        state.discard_editor();
        assert!(!state.editing());
        assert!((state.draft().brightness - 0.64).abs() < 1e-6);
        assert!(!state.changed());
        state.new_background();
        assert!(
            !state.can_overwrite(),
            "a new look has nothing to write over"
        );
    }

    #[test]
    fn a_file_name_keeps_letters_and_drops_the_rest() {
        assert_eq!(
            export_file_name_for("look:aurora", patmos_backdrop::ExportFormat::H264),
            "look aurora.mp4"
        );
        assert_eq!(
            export_file_name_for("...", patmos_backdrop::ExportFormat::H264),
            "backdrop.mp4"
        );
    }

    #[test]
    fn a_file_name_follows_the_format() {
        assert_eq!(
            export_file_name_for("look:aurora", patmos_backdrop::ExportFormat::H264),
            "look aurora.mp4"
        );
        assert_eq!(
            export_file_name_for("look:aurora", patmos_backdrop::ExportFormat::ProRes),
            "look aurora.mov"
        );
    }

    #[test]
    fn the_format_extension_is_added_after_any_other() {
        let mp4 = std::path::PathBuf::from("/tmp/look.mp4");
        let mov = std::path::PathBuf::from("/tmp/look.mov");
        let bare = std::path::PathBuf::from("/tmp/look");
        assert_eq!(
            with_export_extension(mp4.clone(), patmos_backdrop::ExportFormat::ProRes),
            std::path::PathBuf::from("/tmp/look.mp4.mov")
        );
        assert_eq!(
            with_export_extension(mov, patmos_backdrop::ExportFormat::H264),
            std::path::PathBuf::from("/tmp/look.mov.mp4")
        );
        assert_eq!(
            with_export_extension(bare, patmos_backdrop::ExportFormat::ProRes),
            std::path::PathBuf::from("/tmp/look.mov")
        );
    }

    #[test]
    fn export_choices_survive_a_restart_and_leave_the_fingerprint() {
        let mut library = Library::open_in_memory().expect("library");
        let mut state = State::load(&library);
        let id = state.selected().expect("look");
        let before = fingerprint(&state.book.entry(id).expect("saved").recipe);
        state.set_export_size_index(1);
        state.set_export_fps_index(2);
        state.set_export_format(patmos_backdrop::ExportFormat::ProRes);
        state.store(&mut library).expect("store");
        let after = fingerprint(&state.book.entry(id).expect("saved").recipe);
        assert_eq!(before, after, "export choices must not change a look");
        let loaded = State::load(&library);
        assert_eq!(loaded.export_size_index(), 1);
        assert_eq!(loaded.export_fps_index(), 2);
        assert_eq!(
            loaded.export_format(),
            patmos_backdrop::ExportFormat::ProRes
        );
        let options = loaded.export_options(Some([1921, 1081]));
        assert_eq!(
            (options.width, options.height, options.fps),
            (3840, 2160, 60)
        );
        let projector = {
            let mut again = loaded;
            again.set_export_size_index(5);
            again.export_options(Some([1921, 1081]))
        };
        assert_eq!((projector.width, projector.height), (1920, 1080));
    }

    #[test]
    fn the_card_offers_every_named_size() {
        let mut state = fresh();
        let cases = [
            (0, ExportSize::FullHd, 1920, 1080),
            (1, ExportSize::Uhd, 3840, 2160),
            (2, ExportSize::Hd, 1280, 720),
            (3, ExportSize::Wide, 5760, 1200),
            (4, ExportSize::Portrait, 1080, 1920),
        ];
        for (index, size, width, height) in cases {
            state.set_export_size_index(index);
            assert_eq!(state.export_choices.size, size);
            assert_eq!(state.export_size_index(), index);
            let options = state.export_options(None);
            assert_eq!((options.width, options.height), (width, height), "{size:?}");
        }
        state.set_export_size_index(5);
        assert_eq!(state.export_choices.size, ExportSize::Projector);
        assert_eq!(state.export_size_index(), 5);
        let projector = state.export_options(Some([1921, 1081]));
        assert_eq!((projector.width, projector.height), (1920, 1080));
    }

    #[test]
    fn a_saved_projector_size_falls_back_without_rewriting_the_setting() {
        let mut library = Library::open_in_memory().expect("library");
        let mut state = State::load(&library);
        state.set_export_size_index(5);
        state.store(&mut library).expect("store");
        let loaded = State::load(&library);
        assert_eq!(loaded.export_choices.size, ExportSize::Projector);
        assert_eq!(loaded.shown_export_size_index(false), 0);
        assert_eq!(loaded.shown_export_size_index(true), 5);
        let options = loaded.export_options(None);
        assert_eq!((options.width, options.height), (1920, 1080));
        let again = State::load(&library);
        assert_eq!(
            again.export_choices.size,
            ExportSize::Projector,
            "the fallback must not overwrite the saved choice"
        );
    }

    #[test]
    fn a_finished_export_waits_to_be_shown_in_the_folder() {
        let mut state = fresh();
        let path = PathBuf::from("/tmp/look.mp4");
        state.finish_export_for_test(path.clone());
        assert!(state.take_export_offer(), "the window offers the folder");
        assert!(
            !state.take_export_offer(),
            "the offer is once, so closing the notice does not bring it back"
        );
        assert_eq!(
            state.take_export_reveal(),
            Some(path),
            "the file stays until the operator asks"
        );
    }

    #[test]
    fn salvar_on_the_live_look_keeps_it_on_air_until_usar_agora() {
        let mut state = fresh();
        state.click_tile(id_named(&state, "look:rays"));
        state.pick(Slot::Light, 3);
        state.save_as_new("Minha");
        let mine = id_named(&state, "Minha");
        state.put_live("Minha");
        let live = state.book.live().clone();
        state.set_brightness(0.41);
        assert!(state.overwrite("Minha"));
        assert_eq!(state.book.live(), &live, "Salvar leaves the projector");
        assert_eq!(state.book.live_id(), Some(mine));
        assert_eq!(state.live_name().as_deref(), Some("Minha"));
        assert_eq!(
            state.live_name().as_deref(),
            state.selected_name(),
            "the editor caption still names the look on air"
        );
        assert!(
            state
                .tiles()
                .iter()
                .any(|tile| tile.id == mine && tile.live),
            "the live tile stays marked"
        );
        assert!(
            state
                .all_tiles()
                .iter()
                .any(|tile| tile.id == mine && tile.live),
            "the strip still marks it live"
        );
        assert!(
            !state.live_and_unchanged(),
            "Usar agora stays available while the projector has the old picture"
        );
        state.ask_delete(mine);
        assert_eq!(state.deleting(), None, "the live look cannot be deleted");
        assert!(!state.book.remove(mine));
        state.put_live("Minha");
        assert!((state.book.live().brightness - 0.41).abs() < 1e-6);
        assert_eq!(state.book.live_id(), Some(mine));
        assert!(state.live_and_unchanged());
    }

    fn phase_gap(a: f32, b: f32) -> f32 {
        let gap = (a - b).abs();
        gap.min(1.0 - gap)
    }

    fn draft_phase(state: &State, now: Instant) -> f32 {
        let (started, at) = state.draft_clock(now);
        let elapsed = at.saturating_duration_since(started).as_secs_f32();
        patmos_backdrop::phase(elapsed, state.draft().loop_seconds)
    }

    fn live_phase(state: &State, now: Instant) -> f32 {
        let sample = state.picture().sample(now).expect("on");
        let elapsed = sample
            .at
            .saturating_duration_since(sample.started)
            .as_secs_f32();
        patmos_backdrop::phase(elapsed, sample.recipe.loop_seconds)
    }

    fn park_draft_at(state: &mut State, phase: f32) {
        let loop_seconds = state.draft().loop_seconds;
        let elapsed = Duration::from_secs_f32(phase * loop_seconds);
        state.draft_started = Instant::now().checked_sub(elapsed).expect("draft clock");
    }

    fn park_live_at(state: &mut State, phase: f32) {
        let loop_seconds = state.book.live().loop_seconds;
        let elapsed = Duration::from_secs_f32(phase * loop_seconds);
        let now = Instant::now();
        state.live_started = now.checked_sub(elapsed).expect("live clock");
        state.on = true;
    }

    #[test]
    fn a_new_speed_keeps_the_draft_phase() {
        let mut state = fresh();
        park_draft_at(&mut state, 0.5);
        let before = draft_phase(&state, Instant::now());
        state.set_speed(1.0);
        let after = draft_phase(&state, Instant::now());
        assert!(
            phase_gap(before, after) < 0.001,
            "draft phase jumped from {before} to {after}"
        );
    }

    #[test]
    fn a_speed_change_near_the_loop_end_keeps_the_draft_phase() {
        let mut state = fresh();
        park_draft_at(&mut state, 0.999);
        let before = draft_phase(&state, Instant::now());
        state.set_speed(1.0);
        let after = draft_phase(&state, Instant::now());
        assert!(
            phase_gap(before, after) < 0.001,
            "draft phase jumped from {before} to {after} across the loop end"
        );
    }

    #[test]
    fn put_live_near_the_loop_end_keeps_the_live_phase() {
        let mut state = fresh();
        park_live_at(&mut state, 0.999);
        state.set_speed(1.0);
        let before = live_phase(&state, Instant::now());
        state.put_live("Evening");
        let after = live_phase(&state, Instant::now());
        assert!(
            phase_gap(before, after) < 0.001,
            "live phase jumped from {before} to {after} across the loop end"
        );
    }

    #[test]
    fn put_live_with_the_same_scenes_keeps_the_live_phase() {
        let mut state = fresh();
        park_live_at(&mut state, 0.5);
        state.set_speed(1.0);
        let before = live_phase(&state, Instant::now());
        state.put_live("Evening");
        let after = live_phase(&state, Instant::now());
        assert!(
            phase_gap(before, after) < 0.001,
            "live phase jumped from {before} to {after}"
        );
    }

    #[test]
    fn put_live_with_other_scenes_leaves_the_live_clock() {
        let mut state = fresh();
        park_live_at(&mut state, 0.5);
        let started = state.live_started;
        let rays = id_named(&state, "look:rays");
        let silk = id_named(&state, "look:silk");
        state.click_tile(rays);
        assert_eq!(
            state.live_started, started,
            "the first click keeps the clock"
        );
        let started = state.live_started;
        state.click_tile(silk);
        assert_ne!(
            state.book.live().movements(),
            state.book.entry(rays).expect("rays").recipe.movements()
        );
        assert_eq!(
            state.live_started, started,
            "other scenes leave the clock as today"
        );
    }

    #[test]
    fn a_speed_change_while_frozen_leaves_the_held_frame_and_unfreezing_continues() {
        let mut state = fresh();
        park_live_at(&mut state, 0.4);
        let start = Instant::now();
        let frozen_at = start;
        state.sync_hold(true, frozen_at);
        let later = frozen_at + Duration::from_secs(10);
        let held = live_phase(&state, later);
        let held_at = state.picture().sample(later).expect("on").at;
        state.set_speed(1.0);
        assert!(
            phase_gap(live_phase(&state, later), held) < 0.001,
            "set_speed leaves the live picture"
        );
        state.put_live("Evening");
        let still_held = state.picture().sample(later).expect("on");
        assert_eq!(
            still_held.at, held_at,
            "freeze still holds the same instant"
        );
        let after = live_phase(&state, later);
        assert!(
            phase_gap(held, after) < 0.001,
            "held frame jumped from {held} to {after}"
        );
        state.sync_hold(false, later);
        let running = live_phase(&state, later);
        assert!(
            phase_gap(held, running) < 0.001,
            "unfreezing jumped from {held} to {running}"
        );
    }

    #[test]
    fn opening_and_saving_a_look_keeps_its_fingerprint_outside_the_speed_range() {
        for seconds in [1.0_f32, 90.0] {
            let mut state = fresh();
            state.set_brightness(0.23);
            state.save_as_new("Minha");
            let id = id_named(&state, "Minha");
            state.book.draft_mut().loop_seconds = seconds;
            assert!(state.overwrite("Minha"));
            let before = fingerprint(&state.book.entry(id).expect("saved").recipe);
            state.open_editor(Some(id));
            assert!(
                (state.draft().loop_seconds - seconds).abs() < 1e-4,
                "opening clamped {seconds} to {}",
                state.draft().loop_seconds
            );
            assert!(state.overwrite("Minha"));
            let after = fingerprint(&state.book.entry(id).expect("saved").recipe);
            assert_eq!(
                before, after,
                "saving unchanged changed the fingerprint at {seconds} s"
            );
        }
    }

    #[test]
    fn each_basico_control_changes_only_its_own_field_and_not_the_projector() {
        let mut state = fresh();
        let live = state.book.live().clone();
        state.open_editor(None);
        let start = state.draft().clone();

        state.set_brightness(0.21);
        let mut only = start.clone();
        only.brightness = 0.21;
        assert_eq!(state.draft(), &only);
        assert_eq!(state.book.live(), &live);

        state.set_loop_seconds(8.0);
        only.loop_seconds = 8.0;
        assert_eq!(state.draft(), &only);
        assert_eq!(state.book.live(), &live);

        state.set_vignette(0.8);
        only.vignette = 0.8;
        assert_eq!(state.draft(), &only);
        assert_eq!(state.book.live(), &live);

        state.set_grain(3.0);
        only.grain = 3.0;
        assert_eq!(state.draft(), &only);
        assert_eq!(state.book.live(), &live);

        state.set_movement(0, 4);
        only.scene = 4;
        assert_eq!(state.draft().scene, 4);
        assert_eq!(state.draft().brightness, only.brightness);
        assert_eq!(state.draft().loop_seconds, only.loop_seconds);
        assert_eq!(state.draft().vignette, only.vignette);
        assert_eq!(state.draft().grain, only.grain);
        assert_eq!(state.book.live(), &live);
    }

    #[test]
    fn the_editor_opens_on_basico_and_the_tab_is_not_saved() {
        let mut state = fresh();
        state.open_editor(None);
        assert_eq!(state.editor_tab(), EditorTab::Start);
        state.set_editor_tab(EditorTab::Cores);
        assert_eq!(state.editor_tab(), EditorTab::Cores);
        state.close_editor();
        state.open_editor(None);
        assert_eq!(state.editor_tab(), EditorTab::Start);
    }

    #[test]
    fn a_loop_outside_the_slider_keeps_its_seconds_until_the_slider_moves() {
        let mut state = fresh();
        state.book.draft_mut().loop_seconds = 1.0;
        assert!((state.loop_seconds() - 1.0).abs() < 1e-4);
        assert!((state.slider_loop_seconds() - 2.0).abs() < 1e-4);
        state.set_loop_seconds(state.slider_loop_seconds());
        assert!((state.draft().loop_seconds - 2.0).abs() < 1e-4);
    }

    #[test]
    fn typed_bpm_and_beats_set_the_loop_and_fit_beats_outside_the_slider() {
        let mut state = fresh();
        state.open_editor(None);
        park_draft_at(&mut state, 0.5);
        let before = draft_phase(&state, Instant::now());
        state.type_bpm("120".to_owned());
        state.commit_bpm();
        state.type_beats("4".to_owned());
        state.commit_beats();
        let after = draft_phase(&state, Instant::now());
        assert!(
            phase_gap(before, after) < 0.001,
            "BPM change jumped the preview from {before} to {after}"
        );
        assert!(
            (state.loop_seconds() - 2.0).abs() < 1e-4,
            "120 BPM with 4 beats is 2 s, got {}",
            state.loop_seconds()
        );
        assert_eq!(state.bpm_text(), "120");
        assert_eq!(state.beats_text(), "4");

        state.type_beats("1".to_owned());
        state.commit_beats();
        assert_eq!(
            state.beats_text(),
            "4",
            "1 beat at 120 BPM is 0.5 s; the field shows the beats really used"
        );
        assert!(
            (state.loop_seconds() - 2.0).abs() < 1e-4,
            "fitted loop is 2 s, got {}",
            state.loop_seconds()
        );
    }

    #[test]
    fn a_beat_count_that_is_no_number_is_refused_and_a_huge_one_is_bounded() {
        // No BPM yet, so nothing runs the fitting loop.
        let mut state = fresh();
        state.open_editor(None);
        state.type_beats("8".to_owned());
        state.commit_beats();
        for text in ["inf", "-inf", "NaN", "1e40"] {
            state.type_beats(text.to_owned());
            state.commit_beats();
            assert_eq!(state.beats_text(), "", "{text}");
        }
        state.type_beats("9".repeat(38));
        state.commit_beats();
        assert_eq!(state.beats_text(), "200", "60 s at 200 BPM");
    }

    #[test]
    fn a_dot_in_the_export_name_is_not_taken_for_the_extension() {
        use patmos_backdrop::ExportFormat::{H264, ProRes};
        let at = |name: &str, format| with_export_extension(PathBuf::from(name), format);
        assert_eq!(
            at("/x/Louvor 2.5", H264),
            PathBuf::from("/x/Louvor 2.5.mp4")
        );
        assert_eq!(
            at("/x/Louvor 2.5", ProRes),
            PathBuf::from("/x/Louvor 2.5.mov")
        );
        assert_eq!(at("/x/Louvor.MP4", H264), PathBuf::from("/x/Louvor.MP4"));
        assert_eq!(
            at("/x/Louvor.mp4", ProRes),
            PathBuf::from("/x/Louvor.mp4.mov")
        );
    }

    #[test]
    fn an_appended_extension_never_lands_on_an_existing_file() {
        let dir = tempfile::tempdir().expect("a temp dir");
        std::fs::write(dir.path().join("Louvor 2.5.mp4"), b"kept").expect("write");
        assert_eq!(
            with_export_extension(
                dir.path().join("Louvor 2.5"),
                patmos_backdrop::ExportFormat::H264
            ),
            dir.path().join("Louvor 2.5 (2).mp4")
        );
    }

    #[test]
    fn moving_the_speed_slider_clears_the_bpm() {
        let mut state = fresh();
        state.open_editor(None);
        state.type_bpm("120".to_owned());
        state.commit_bpm();
        state.type_beats("4".to_owned());
        state.commit_beats();
        assert_eq!(state.bpm_text(), "120");
        state.set_loop_seconds(8.0);
        assert_eq!(state.bpm_text(), "", "the slider clears the BPM");
        assert!((state.loop_seconds() - 8.0).abs() < 1e-4);
    }

    #[test]
    fn sortear_changes_the_draft_and_undo_brings_it_back() {
        let mut state = fresh();
        state.open_editor(None);
        state.type_bpm("90".to_owned());
        state.commit_bpm();
        let before = state.draft_snapshot();
        state.sortear(7);
        assert_ne!(state.draft_snapshot().recipe, before.recipe);
        assert_eq!(state.draft_snapshot().recipe.grain, before.recipe.grain);
        assert_eq!(state.bpm_text(), "");
        assert_eq!(state.chosen_layer(), 0);
    }

    #[test]
    fn sortear_leaves_what_is_locked() {
        let mut state = fresh();
        state.open_editor(None);
        state.set_lock(0, true);
        state.set_lock(1, true);
        let before = state.draft_snapshot().recipe;
        state.sortear(7);
        let after = state.draft_snapshot().recipe;
        assert_eq!(after.scene, before.scene);
        assert_eq!(after.colors, before.colors);
        assert_ne!(after, before, "the settings were drawn");
        state.set_lock(2, true);
        state.sortear(9);
        assert_eq!(state.draft_snapshot().recipe, after);
    }

    #[test]
    fn keeping_a_shipped_look_copies_it_once_and_leaves_the_wall() {
        let mut state = fresh();
        let rays = id_named(&state, "look:rays");
        state.open_editor(Some(rays));
        state.put_live("look:rays");
        let wall = state.book.live().clone();
        let shipped = state.look_recipe(rays).expect("shipped");
        assert!(!state.keep("Copy"), "nothing changed");
        state.set_loop_seconds(9.0);
        assert!(state.keep("Copy"));
        let copy = state.selected().expect("copy");
        assert_ne!(copy, rays);
        state.set_loop_seconds(11.0);
        assert!(state.keep("Other"));
        assert_eq!(state.selected(), Some(copy), "one copy");
        assert_eq!(state.entry_name(copy), Some("Copy"));
        assert_eq!(state.look_recipe(rays), Some(shipped));
        assert_eq!(state.book.live(), &wall);
    }

    #[test]
    fn opening_another_look_clears_the_bpm() {
        let mut state = fresh();
        state.open_editor(None);
        state.type_bpm("90".to_owned());
        state.commit_bpm();
        assert_eq!(state.bpm_text(), "90");
        let rays = id_named(&state, "look:rays");
        state.open_editor(Some(rays));
        assert_eq!(state.bpm_text(), "");
        state.type_bpm("90".to_owned());
        state.commit_bpm();
        state.new_background();
        assert_eq!(state.bpm_text(), "");
        state.type_bpm("90".to_owned());
        state.commit_bpm();
        state.clear_typed_bpm();
        assert_eq!(state.bpm_text(), "", "Modelos and Sortear clear the BPM");
    }

    #[test]
    fn tap_puts_the_preview_at_phase_0_and_leaves_the_projector() {
        let mut state = fresh();
        state.open_editor(None);
        park_draft_at(&mut state, 0.4);
        park_live_at(&mut state, 0.6);
        let live_started = state.live_started;
        state.tap_preview();
        let after = Instant::now();
        assert!(
            draft_phase(&state, after) < 0.001,
            "preview phase {}",
            draft_phase(&state, after)
        );
        assert_eq!(
            state.live_started, live_started,
            "the projector keeps its own phase"
        );
    }

    #[test]
    fn saving_a_look_with_a_typed_bpm_stores_only_the_loop_seconds() {
        let mut state = fresh();
        state.open_editor(None);
        state.type_bpm("120".to_owned());
        state.commit_bpm();
        state.type_beats("4".to_owned());
        state.commit_beats();
        state.save_as_new("Tempo");
        let id = id_named(&state, "Tempo");
        let recipe = &state.book.entry(id).expect("saved").recipe;
        assert!((recipe.loop_seconds - 2.0).abs() < 1e-4);
        let json = fingerprint(recipe);
        assert!(
            !json.contains("bpm") && !json.contains("beats"),
            "saved recipe {json}"
        );
        state.open_editor(Some(id));
        assert_eq!(state.bpm_text(), "", "BPM is not saved with the look");
        assert!((state.loop_seconds() - 2.0).abs() < 1e-4);
    }

    #[test]
    fn an_added_movement_is_a_sparse_scene_the_look_does_not_use() {
        let mut state = fresh();
        state.open_editor(None);
        state.set_movement(0, 4);
        let used = state.draft().movements();
        state.add_movement();
        let added = *state.draft().movements().last().expect("added");
        let pool = patmos_backdrop::overlay_scenes();
        assert!(pool.contains(&added), "{added} is not a sparse scene");
        assert!(!used.contains(&added), "{added} was already in the look");
        let first = pool
            .into_iter()
            .find(|scene| !used.contains(scene))
            .expect("unused sparse scene");
        assert_eq!(added, first);
        assert!((state.draft().overlays[0].amount - patmos_backdrop::ADDED_AMOUNT).abs() < 1e-6);
    }

    #[test]
    fn changing_an_overlay_scene_changes_only_that_overlay() {
        let mut state = fresh();
        let live = state.book.live().clone();
        state.open_editor(None);
        state.add_movement();
        state.add_movement();
        state.choose_movement(1);
        let start = state.draft().clone();
        let other = start.overlays[0].scene.wrapping_add(1);
        state.set_movement(1, other as usize);
        let mut only = start.clone();
        only.overlays[0].scene = other;
        assert_eq!(state.draft(), &only);
        assert_eq!(state.draft().overlays[1], start.overlays[1]);
        assert_eq!(state.draft().scene, start.scene);
        assert_eq!(state.book.live(), &live);
    }

    #[test]
    fn each_camadas_control_changes_only_the_chosen_movement() {
        let mut state = fresh();
        let live = state.book.live().clone();
        state.open_editor(None);
        state.add_movement();
        state.add_movement();
        state.choose_movement(1);
        let start = state.draft().clone();

        state.set_layer_amount(0.2);
        let mut only = start.clone();
        only.overlays[0].amount = 0.2;
        assert_eq!(state.draft(), &only);
        assert_eq!(state.book.live(), &live);

        state.set_layer_zoom(2.0);
        only.overlays[0].zoom = 2.0;
        assert_eq!(state.draft(), &only);

        state.set_layer_seed(12.0);
        only.overlays[0].seed = 12.0;
        assert_eq!(state.draft(), &only);

        state.set_layer_hue(-40.0);
        only.overlays[0].hue = -40.0;
        assert_eq!(state.draft(), &only);

        state.set_layer_sat(1.4);
        only.overlays[0].sat = 1.4;
        assert_eq!(state.draft(), &only);

        state.set_layer_speed(3.0);
        only.overlays[0].speed = 3;
        assert_eq!(state.draft(), &only);
        assert_eq!(state.draft().overlays[1], start.overlays[1]);
        assert_eq!(state.draft().zoom, start.zoom);
        assert_eq!(state.book.live(), &live);

        state.choose_movement(0);
        let before_base = state.draft().clone();
        state.set_layer_amount(0.1);
        state.set_layer_speed(4.0);
        assert_eq!(
            state.draft(),
            &before_base,
            "the base ignores strength and speed ×"
        );
        state.set_layer_zoom(0.5);
        state.set_layer_seed(8.0);
        state.set_layer_hue(20.0);
        state.set_layer_sat(0.5);
        assert!((state.draft().zoom - 0.5).abs() < 1e-6);
        assert!((state.draft().seed - 8.0).abs() < 1e-6);
        assert!((state.draft().hue - 20.0).abs() < 1e-6);
        assert!((state.draft().sat - 0.5).abs() < 1e-6);
        assert_eq!(state.draft().overlays, before_base.overlays);
        assert_eq!(state.book.live(), &live);
    }

    #[test]
    fn a_seed_above_100_is_kept_until_its_slider_moves() {
        let mut state = fresh();
        state.open_editor(None);
        state.add_movement();
        state.choose_movement(1);
        state.book.draft_mut().overlays[0].seed = 250.0;
        assert!((state.layer_seed() - 250.0).abs() < 1e-4);
        assert!((state.slider_layer_seed() - 100.0).abs() < 1e-4);
        state.set_layer_seed(state.slider_layer_seed());
        assert!((state.draft().overlays[0].seed - 100.0).abs() < 1e-4);
    }

    #[test]
    fn choosing_another_movement_does_not_change_the_draft() {
        let mut state = fresh();
        state.open_editor(None);
        state.add_movement();
        let before = state.draft().clone();
        state.choose_movement(1);
        assert_eq!(state.chosen_movement(), 1);
        assert_eq!(state.draft(), &before);
        state.choose_movement(0);
        assert_eq!(state.chosen_movement(), 0);
        assert_eq!(state.draft(), &before);
    }

    #[test]
    fn a_look_with_five_movements_loads_saves_unchanged_and_the_extras_can_be_removed() {
        let mut state = fresh();
        state.open_editor(None);
        {
            let draft = state.book.draft_mut();
            for scene in 1..5 {
                draft.overlays.push(Default::default());
                draft.overlays.last_mut().expect("overlay").scene = scene;
            }
        }
        assert_eq!(state.draft().movements().len(), 5);
        state.save_as_new("Cinco");
        let id = id_named(&state, "Cinco");
        let before = fingerprint(&state.book.entry(id).expect("saved").recipe);
        state.open_editor(Some(id));
        assert_eq!(state.draft().movements().len(), 5);
        assert!(state.overwrite("Cinco"));
        let after = fingerprint(&state.book.entry(id).expect("saved").recipe);
        assert_eq!(before, after, "saving unchanged changed the picture");
        state.remove_movement(4);
        state.remove_movement(3);
        assert_eq!(state.draft().movements().len(), 3);
        state.add_movement();
        assert_eq!(
            state.draft().movements().len(),
            3,
            "adding stays off until fewer than 3 remain"
        );
        state.remove_movement(2);
        state.add_movement();
        assert_eq!(state.draft().movements().len(), 3);
    }

    #[test]
    fn a_stored_six_look_book_keeps_the_users_looks_and_can_overwrite_them() {
        let mut library = Library::open_in_memory().expect("library");
        let mut entries = Vec::new();
        for (index, look) in patmos_backdrop::LOOKS.iter().take(6).enumerate() {
            entries.push(serde_json::json!({
                "id": index as u64 + 1,
                "name": format!("look:{}", look.id),
                "favorite": look.id == "silk",
                "recipe": look.recipe.clone().sanitized(),
            }));
        }
        let mut minha = patmos_backdrop::LOOKS[0].recipe.clone();
        minha.brightness = 0.31;
        let mut outra = patmos_backdrop::LOOKS[0].recipe.clone();
        outra.brightness = 0.42;
        entries.push(serde_json::json!({
            "id": 7,
            "name": "Minha",
            "favorite": true,
            "recipe": minha.clone().sanitized(),
        }));
        entries.push(serde_json::json!({
            "id": 8,
            "name": "Outra",
            "favorite": false,
            "recipe": outra.sanitized(),
        }));
        let book = serde_json::json!({
            "live": minha.clone().sanitized(),
            "draft": minha.sanitized(),
            "draft_name": "Minha",
            "entries": entries,
            "next_id": 9,
        });
        let stored = serde_json::json!({
            "book": book,
            "filter": 0,
            "selected": 7,
        });
        library.set_setting("backdrop_on", "1").expect("on");
        library
            .set_setting("backdrop_book", &stored.to_string())
            .expect("book");
        let mut state = State::load(&library);
        assert!(
            !state.on,
            "an animated background does not come back after a restart"
        );
        assert_eq!(state.live_name().as_deref(), Some("Minha"));
        assert_eq!(state.book.live_id(), Some(7));
        assert!(state.book.entry(7).expect("Minha").favorite);
        assert_eq!(state.book.entry(8).expect("Outra").name, "Outra");
        assert!(
            state
                .book
                .entries()
                .iter()
                .any(|entry| entry.name == "look:silk" && entry.favorite)
        );
        assert!(state.select_look(7));
        assert!(state.can_overwrite(), "entry 7 is the user's");
        state.set_brightness(0.55);
        assert!(state.overwrite(""));
        assert!(state.select_look(8));
        assert!(state.can_overwrite(), "entry 8 is the user's");
        let rays = id_named(&state, "look:rays");
        assert!(state.select_look(rays));
        assert!(!state.can_overwrite(), "a stock look stays read-only");
        let names: Vec<String> = state
            .book
            .entries()
            .iter()
            .map(|entry| entry.name.clone())
            .collect();
        assert!(names.iter().any(|name| name == "look:aurora-stars"));
        assert!(names.iter().any(|name| name == "look:dawn"));
        assert_eq!(
            names.iter().filter(|name| *name == "Minha").count(),
            1,
            "the user's look is not duplicated"
        );
    }

    fn live_look(state: &mut State, name: &str, scene: usize) -> Picture {
        state.set_movement(0, scene);
        state.put_live(name);
        state.picture()
    }

    #[test]
    fn a_look_that_is_not_ready_keeps_the_previous_one_until_it_is() {
        let mut state = fresh();
        let previous = live_look(&mut state, "Seda", 9);
        let wanted = live_look(&mut state, "Nebulosa", 15);
        assert_ne!(previous.recipe, wanted.recipe);
        let held = choose_shown(&wanted, &previous, false);
        assert_eq!(held.recipe, previous.recipe);
        assert!(held.on);
        let shown = choose_shown(&wanted, &previous, true);
        assert_eq!(shown.recipe, wanted.recipe);
    }

    #[test]
    fn from_layer_off_the_background_stays_until_the_look_is_ready() {
        let mut state = fresh();
        assert!(!state.on);
        let off = state.picture();
        assert!(!off.on);
        let wanted = live_look(&mut state, "Nebulosa", 15);
        let held = choose_shown(&wanted, &off, false);
        assert!(!held.on, "the still or video behind the lyrics stays");
        let shown = choose_shown(&wanted, &off, true);
        assert!(shown.on);
        assert_eq!(shown.recipe, wanted.recipe);
    }

    #[test]
    fn two_looks_put_live_in_a_row_keep_the_last_shown_until_the_newest_is_ready() {
        let mut state = fresh();
        let first = live_look(&mut state, "Seda", 9);
        let second = live_look(&mut state, "Nebulosa", 15);
        let third = live_look(&mut state, "Mandala", 13);
        let held = choose_shown(&second, &first, false);
        assert_eq!(held.recipe, first.recipe);
        let still = choose_shown(&third, &held, false);
        assert_eq!(
            still.recipe, first.recipe,
            "the newest look wins, and the one on screen stays until it is ready"
        );
        let shown = choose_shown(&third, &still, true);
        assert_eq!(shown.recipe, third.recipe);
    }

    #[test]
    fn a_colour_change_on_the_same_scenes_does_not_wait() {
        let mut state = fresh();
        let previous = live_look(&mut state, "Seda", 9);
        state.set_brightness(0.2);
        state.put_live("Seda escura");
        let wanted = state.picture();
        assert_eq!(previous.recipe.movements(), wanted.recipe.movements());
        let shown = choose_shown(&wanted, &previous, true);
        assert_eq!(shown.recipe, wanted.recipe);
    }

    #[test]
    fn a_scheme_changes_only_the_four_colours_and_is_unmarked_after_a_colour_change() {
        let mut state = fresh();
        let live = state.book.live().clone();
        state.open_editor(None);
        let start = state.draft().clone();
        state.apply_scheme(0);
        assert_eq!(
            state.draft().colors,
            patmos_backdrop::PALETTES[0].colors.map(str::to_owned)
        );
        assert_eq!(state.draft().scene, start.scene);
        assert_eq!(state.draft().brightness, start.brightness);
        assert_eq!(state.draft().loop_seconds, start.loop_seconds);
        assert_eq!(state.scheme(), Some(0));
        assert_eq!(state.book.live(), &live, "the projector stays");
        state.pick(Slot::Field, 0);
        assert_eq!(state.scheme(), None, "a colour change unmarks the scheme");
        assert_eq!(state.book.live(), &live);
    }

    #[test]
    fn cor_da_luz_turns_lights_two_and_three_and_those_lights_change_alone() {
        let mut state = fresh();
        let live = state.book.live().clone();
        state.open_editor(None);
        state.book.draft_mut().colors = [
            "#001b37".into(),
            "#d48c64".into(),
            "#74c4dc".into(),
            "#dcd4d4".into(),
        ];
        let before = state.draft().clone();
        state.pick(Slot::Light, 3);
        assert_eq!(state.draft().colors[1], patmos_backdrop::LIGHTS[3].hex);
        assert_eq!(state.draft().colors[0], before.colors[0]);
        assert_ne!(state.draft().colors[2], before.colors[2], "light 2 turns");
        assert_ne!(state.draft().colors[3], before.colors[3], "light 3 turns");
        let turned = state.draft().clone();
        state.pick(Slot::Light2, 0);
        assert_eq!(state.draft().colors[2], patmos_backdrop::LIGHTS[0].hex);
        assert_eq!(state.draft().colors[0], turned.colors[0]);
        assert_eq!(state.draft().colors[1], turned.colors[1]);
        assert_eq!(state.draft().colors[3], turned.colors[3]);
        let after_two = state.draft().clone();
        state.pick(Slot::Light3, 1);
        assert_eq!(state.draft().colors[3], patmos_backdrop::LIGHTS[1].hex);
        assert_eq!(state.draft().colors[..3], after_two.colors[..3]);
        assert_eq!(state.book.live(), &live);
    }

    #[test]
    fn the_editor_picker_changes_the_draft_and_the_quick_panel_still_asks() {
        let mut state = fresh();
        let live = state.book.live().clone();
        state.ask_other(Slot::Light);
        assert!(state.other().is_some(), "the quick panel still asks");
        assert!(state.picker().is_none());
        state.answer_other(false);

        state.open_editor(None);
        state.ask_other(Slot::Light);
        assert!(
            state.other().is_none(),
            "the editor does not ask for a code"
        );
        let picker = state.picker().expect("picker");
        assert_eq!(picker.0, Slot::Light);
        state.set_picker_color("#8a4dff");
        assert_eq!(state.draft().colors[1], "#8a4dff");
        assert_eq!(
            state.book.live(),
            &live,
            "dragging never reaches the projector"
        );
        state.close_picker();
        assert!(state.picker().is_none());
    }

    #[test]
    fn applying_a_look_then_undoing_gives_back_the_same_draft() {
        let mut state = fresh();
        state.open_editor(None);
        state.set_brightness(0.42);
        state.set_vignette(0.11);
        let before = state.draft().clone();
        let live = state.book.live().clone();
        let looks = state.look_count();
        state.open_modelos();
        apply(&mut state, 0);
        assert_ne!(state.draft(), &before, "the look changes the draft");
        assert_eq!(state.book.live(), &live, "the projector stays");
        assert_eq!(
            state.look_count(),
            looks,
            "applying does not enter the book"
        );
        assert!(state.undo_draft(), "one step of undo");
        assert_eq!(state.draft(), &before);
        assert_eq!(state.book.live(), &live);
    }

    #[test]
    fn keep_my_colours_leaves_the_four_colours() {
        let mut state = fresh();
        state.open_editor(None);
        let colours = state.draft().colors.clone();
        state.open_modelos();
        state.set_keep_colours(true);
        state.apply_modelo(0);
        assert_eq!(state.draft().colors, colours);
        let look = patmos_backdrop::presets()[0].recipe();
        assert_eq!(state.draft().scene, look.scene);
        assert!((state.draft().brightness - look.brightness).abs() < 1e-5);
    }

    #[test]
    fn opening_modelos_scrolling_and_closing_adds_nothing_to_the_book() {
        let mut state = fresh();
        state.open_editor(None);
        let looks = state.look_count();
        let live = state.book.live().clone();
        state.open_modelos();
        assert!(state.modelos_open());
        state.see_modelos(&[0, 1, 2, 3]);
        state.see_modelos(&[8, 9, 10, 11]);
        state.close_modelos();
        assert!(!state.modelos_open());
        assert_eq!(state.look_count(), looks);
        assert_eq!(state.book.live(), &live);
        assert_eq!(patmos_backdrop::LOOKS.len(), 8, "LOOKS is the stock set");
    }

    #[test]
    fn only_visible_modelo_tiles_are_asked_for_one_at_a_time() {
        let mut queue = StillQueue::default();
        queue.see(&["a".into(), "b".into(), "c".into()]);
        assert_eq!(queue.next_ask().as_deref(), Some("a"));
        assert_eq!(queue.next_ask(), None, "one at a time");
        queue.finish("a");
        assert_eq!(queue.next_ask().as_deref(), Some("b"));
        queue.see(&["c".into(), "d".into()]);
        queue.finish("b");
        assert_eq!(
            queue.next_ask().as_deref(),
            Some("c"),
            "b was in flight; the next visible tile is c"
        );
        queue.finish("c");
        queue.see(&["d".into()]);
        assert_eq!(queue.next_ask().as_deref(), Some("d"));
        queue.see(&[]);
        queue.finish("d");
        assert_eq!(queue.next_ask(), None, "nothing visible, nothing asked");
    }

    /// A look applied as the editor's intents apply it.
    fn apply(state: &mut State, index: usize) {
        let before = state.draft_snapshot();
        state.apply_modelo(index);
        state.keep_change(before, None);
    }

    #[test]
    fn a_drag_is_one_step_and_the_next_one_another() {
        let mut state = fresh();
        state.open_editor(None);
        assert!(!state.can_undo());
        let drag = |state: &mut State, value: f32| {
            let group = ("brightness", 0);
            let before = state.draft_snapshot();
            state.set_brightness(value);
            state.keep_change(before, Some(group));
        };
        let first = state.draft().clone();
        drag(&mut state, 0.2);
        drag(&mut state, 0.3);
        state.end_change_group();
        let second = state.draft().clone();
        drag(&mut state, 0.4);
        assert!(state.undo_draft());
        assert_eq!(state.draft(), &second);
        assert!(state.undo_draft());
        assert_eq!(state.draft(), &first);
        assert!(!state.can_undo());
    }

    #[test]
    fn undo_gives_back_the_draft_from_before_the_last_look() {
        let mut state = fresh();
        state.open_editor(None);
        state.set_brightness(0.42);
        let before = state.draft().clone();
        let live = state.book.live().clone();
        apply(&mut state, 1);
        assert_ne!(state.draft(), &before);
        assert!(state.undo_draft(), "one step of undo");
        assert_eq!(state.draft(), &before);
        assert_eq!(state.book.live(), &live);
    }
}
