//! The operator window and the output window.
//!
//! The output is drawn by its own thread ([`projector`]), or as a deferred viewport. Both windows
//! share one [`shared::Shared`]; the output paints only from the published
//! [`output_frame::OutputFrame`]. The lock is held only to apply a command or copy
//! the state, never while drawing. Panels live in the sibling modules; this file owns
//! [`PatmosApp`] and the frame loop.

mod announce;
mod announce_undo;
mod atlas;
mod auto_mode;
mod background;
mod backgrounds_panel;
mod backup;
mod compare;
mod db_writer;
mod deck;
#[cfg(feature = "design")]
pub(crate) mod design;
mod emet;
mod file_dialog;
mod find_any;
mod format_bar;
pub(crate) mod fundo_search;
mod generated;
#[cfg(test)]
mod guards;
mod imports;
mod item_rename;
mod keys;
mod library_items;
mod library_panel;
mod live;
mod live_video;
mod make_from;
#[cfg(test)]
mod measure;
mod modals;
pub(crate) use backup::KEY_KEPT;
pub(crate) use modals::song_problem_text;
mod edit_deck;
mod edit_file;
mod edit_fundo;
mod native_menu;
mod new_song;
mod notices;
mod obs;
mod output_frame;
mod output_mode;
mod output_watch;
mod outside;
mod projector;
mod ready;
mod recording;
mod remote;
pub(in crate::app) mod remote_panel;
mod right_column;
mod run_column;
mod run_fixed;
mod run_setup;
mod screen_watch;
mod section_autoplay;
mod settings;
mod settings_undo;
mod shared;
mod sidebar;
mod slide_list;
mod song_centre;
mod song_detail;
mod song_page;
mod song_search;
mod sound;
mod stall_test;
mod start;
pub(crate) mod still_texture;
mod template_editor;
mod ui_state;
mod undo;
mod updates;
mod video_texture;
mod videos;
mod view;
mod viewer;
mod window_edges;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use eframe::egui;
use patmos_core::auto_mode::AutoMode;
use patmos_core::{
    Clear, Command, FrameStats, OutputState, Playback, Position, Row, Song, Step, TemplateKey,
    Timing,
};
use patmos_library::{
    Event, ItemId, Library, LibraryError, Media, MediaId, RunItem, SessionState, SongId,
    SongSummary, TemplateId, VersionId, VideoEnd,
};

use crate::i18n::Tr;
use crate::media::ThumbnailPump;
use crate::session::{
    PointerEffect, PreviewSlide, Selection, Session, kept_selection, pointer_effect,
};

use crate::background::{BackgroundCache, BackgroundPump};
use crate::templates::TemplateStore;

use remote_panel::RemoteDesk;

pub use background::{Background, decode_background};
pub use output_mode::{OutputMode, choose_output_mode};
pub use projector::{ProjectorLink, ProjectorWindow};
pub(crate) use settings::{saved_output_monitor, saved_output_screen};

use keys::{apply_command, take_commands};
use live::{Live, VideoCommand};
use live_video::restored_video_starts_paused;
use shared::{Shared, current_output, restored_start, retarget, settled_output, with_shared};
use template_editor::text_models::TextModelsData;
const OUTPUT_VIEWPORT: &str = "patmos-output";

/// Where the text field with the keyboard is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextField {
    /// In a sheet or in the page over the middle column.
    Panel,
    /// The search of the Fundos strip.
    Fundos,
    /// On the operating surface: a section's name, a slide's text.
    Inline,
}

enum Flag {
    Panel,
    Live,
    Graph,
    Fundos,
}

fn auto_mark(view: auto_mode::AutoView) -> view::AutoMark {
    match view {
        auto_mode::AutoView::Off => view::AutoMark::Off,
        auto_mode::AutoView::Waiting => view::AutoMark::Waiting,
        auto_mode::AutoView::Remaining(fraction) => view::AutoMark::Remaining(fraction),
    }
}

/// The song the slide list, graph and chips are showing.
#[derive(Clone)]
struct Shown {
    song: Song,
    arrangement: Vec<Step>,
    rows: Vec<Row>,
}

/// A click collected while drawing, applied after the panels so the borrow ends first.
enum Action {
    /// A run-order row. `double` is the second click of a double click.
    SelectItem {
        id: ItemId,
        double: bool,
    },
    /// A slide row. `double` is the second click of a double click.
    Row {
        index: usize,
        double: bool,
    },
    /// A graph node. `double` is the second click of a double click.
    Node {
        section: usize,
        double: bool,
    },
    /// An arrangement chip. `double` is the second click of a double click.
    Chip {
        step: usize,
        double: bool,
    },
    Command(Command),
    /// Play, pause, restart or seek on the live video handle.
    Video(VideoCommand),
    /// Play on a video that is not live yet. Opens it at 0.
    SendVideoLive(ItemId),
    /// "Ao terminar" on a video item.
    SetVideoEnd {
        item: ItemId,
        end: VideoEnd,
    },
    /// The Auto button. Key A toggles the same flag without going through an action.
    ToggleAuto,
    RenameDeck(ItemId),
    SetDeckInterval {
        item: ItemId,
        interval_ms: Option<u32>,
    },
    PromptDeckInterval(ItemId),
    ToggleDeckLoop(ItemId),
    RemoveDeckImage {
        item: ItemId,
        index: usize,
    },
    ReorderDeck {
        item: ItemId,
        from: usize,
        to: usize,
    },
    RemoveItem(ItemId),
    EditArrangement,
    /// ✎ on a lyric row. Opens the in-place editor.
    BeginSlideEdit {
        index: usize,
    },
    SaveSlideEdit,
    CancelSlideEdit,
    /// One background for every item, or `None` to follow the chain again.
    /// The quick strip sends this.
    SetBackgroundOverride(Option<MediaId>),
    /// A run-order item chose a template. `None` uses the event's.
    SetItemTemplate {
        item: ItemId,
        template: Option<TemplateId>,
    },
    /// A song chose its default text model. `None` follows the run order's. The picker above
    /// the song's preview sends it.
    SetSongTemplate {
        song: SongId,
        template: Option<TemplateId>,
    },
    /// "Gravar tempos" on the selection.
    OpenRecording,
    /// "Gravar tempos" in the run-order menu. Selects that item, then opens the view.
    RecordItem(ItemId),
}

/// What a background swatch draws.
#[derive(Clone)]
enum Swatch {
    Image(egui::TextureHandle),
    Film,
    Pending,
}

/// One slide row, open for editing. `row` is where the box is drawn.
struct SlideEdit {
    row: usize,
    section: usize,
    slide: usize,
    text: String,
    /// Take focus on the next draw, so command keys stop and Esc cancels.
    focus: bool,
}

/// Which open list the file selection belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MediaList {
    Library,
    Deck(i64),
    Backgrounds(Option<ui_state::BackgroundFilter>),
}

fn gesture_media(gesture: patmos_core::Gesture<i64>) -> patmos_core::Gesture<MediaId> {
    match gesture {
        patmos_core::Gesture::Click(key) => patmos_core::Gesture::Click(MediaId(key)),
        patmos_core::Gesture::Toggle(key) => patmos_core::Gesture::Toggle(MediaId(key)),
        patmos_core::Gesture::Range(key) => patmos_core::Gesture::Range(MediaId(key)),
        patmos_core::Gesture::Right(key) => patmos_core::Gesture::Right(MediaId(key)),
        patmos_core::Gesture::All => patmos_core::Gesture::All,
    }
}

/// The wall as Congelar holds it.
struct FrozenMark {
    item: Option<ItemId>,
    title: Option<String>,
    place: Option<(usize, usize)>,
}

/// What a tile clicked in Fundos is being chosen for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choosing {
    /// A run-order item: this run order only.
    Item(ItemId),
    /// A library song: every run order.
    Song(patmos_library::SongId),
}

pub struct PatmosApp {
    shared: Arc<Mutex<Shared>>,
    /// The language chosen for the next start. [`Self::tr`] is the one on screen.
    language: String,
    /// What the output window paints. It reads this and not [`Self::shared`].
    output_frames: Arc<output_frame::OutputFrames>,
    /// The output window with its own render thread. `None`: the output is a deferred viewport.
    projector: Option<Arc<ProjectorLink>>,
    /// The next pass runs the ui even if this window is hidden.
    hidden_ui_asked: bool,
    /// `PATMOS_STALL_TEST=1`.
    stall_test: Option<stall_test::StallTest>,
    /// The renderer's GPU, from the first frame. Video players write their frames to it.
    gpu: Option<eframe::egui_wgpu::RenderState>,
    background: Background,
    /// Live lyrics background from the Plugins page. Off until the operator turns it on.
    backdrop: crate::backdrop::State,
    /// The backdrop the operator window last painted, held while a shader compiles.
    backdrop_shown: std::sync::Mutex<crate::backdrop::Shown>,
    /// The fundo animado sheet was opened from the strip: closing it drops the unsaved draft.
    fundo_sheet: bool,
    windowed: bool,
    /// Inner size of the windowed output, in points. Ignored when the output is fullscreen.
    windowed_size: [f32; 2],
    /// Screens last read from the event loop. Empty until the first list.
    screens: Vec<crate::monitors::Screen>,
    /// The saved projector, so a reorder still finds it.
    saved_screen: Option<crate::monitors::Screen>,
    /// The screen the operator window is on, when the window can say.
    operator_screen: Option<crate::monitors::Screen>,
    /// `--output-monitor` was given: that index wins over the saved screen.
    monitor_from_flag: bool,
    /// Telas has "Só no Programa" chosen: no output window. See [`PatmosApp::program_only`].
    program_only_chosen: bool,
    /// Launch had fewer than two screens and no saved projector: a later screen is offered.
    awaiting_church_screen: bool,
    /// A screen that appeared and is not the saved projector.
    church_offer: Option<crate::monitors::Screen>,
    /// The event loop (or a test) has given a screen list.
    saw_screens: bool,
    /// How many times the output window has been toggled. Not saved: a launch starts at
    /// zero, which is shown. See [`projection_shown`].
    projection_toggles: u32,
    /// Display-on request, held while the projection is shown.
    awake: crate::awake::KeepAwake,
    /// The menus in the system menu bar, when the system has one (macOS).
    native_menu: Option<native_menu::NativeMenu>,
    /// The bar is the window's title strip: it leaves room for the window buttons and drags.
    title_strip: bool,
    /// The operator window has no system frame: the bar draws the window buttons and the
    /// window draws its own resize edges (Windows, Linux).
    custom_frame: bool,
    output_id: egui::ViewportId,
    tr: Tr,
    library: Arc<Mutex<Library>>,
    /// Files selected in the open deck, the library, or the backgrounds list. Not saved.
    media_pick: patmos_core::Pick<patmos_library::MediaId>,
    /// Which list `media_pick` belongs to. Closing that list clears the set.
    media_list: Option<MediaList>,
    remote: RemoteDesk,
    /// obs-websocket on the livestream computer. The client owns the thread.
    obs_client: patmos_obs::ObsClient,
    obs_settings: patmos_obs::ObsSettings,
    /// Last settings written and handed to the client. A focus loss that changes nothing
    /// does not reconnect.
    obs_saved: patmos_obs::ObsSettings,
    /// The port box. Parsed when it loses focus, so a half-typed value is not a port yet.
    obs_port_text: String,
    /// Media Source name. Empty means a video moment sends nothing.
    obs_media_input: String,
    /// Program scene while a video item is live. Empty leaves the scene alone.
    obs_scene_during: String,
    /// Program scene when that item ends or leaves. Empty leaves the scene alone.
    obs_scene_after: String,
    /// Last playback rows written. Editing them does not reconnect.
    obs_playback_saved: (String, String, String),
    /// "Testar" stops the source at this instant. A real video moment cancels it.
    obs_test_until: Option<Instant>,
    event: Event,
    /// The open run order is locked (read when the run order changes).
    run_locked: bool,
    /// The last song that went on air without joining the run order. It is on air while
    /// `live` is its id.
    outside: Option<outside::OutsideSong>,
    /// The fixed sections the open run order lacks, read by `reload_fixed`.
    run_missing_fixed: Vec<(i64, String)>,
    /// A run-order step was taken: after this frame, see whether it reached a locked run order.
    fixed_check: bool,
    /// The open run order's checklist (new interface), read by `reload_run_meta`.
    run_checks: Vec<patmos_library::EventCheck>,
    /// Name of the template the open run order came from.
    run_template: Option<String>,
    /// A question the run-order column waits on.
    run_pending: Option<run_column::RunPending>,
    /// The rows of the run order chosen with Ctrl/Cmd or Shift.
    run_pick: patmos_core::Pick<i64>,
    /// The section added on the previous frame. This frame focuses its name and selects the
    /// whole title, then the id is dropped so a redraw does not take focus again.
    run_name_edit: Option<ItemId>,
    ready: ready::Ready,
    /// "Testar som" is playing.
    sound_test: Option<std::sync::mpsc::Receiver<Result<(), patmos_video::VideoError>>>,
    /// The row just added, for the run order to scroll to on the next frame.
    run_reveal: Option<ItemId>,
    /// The section just made, while making it is still the last change.
    run_new_section: Option<ItemId>,
    /// "Novo roteiro", the template sheet's draft and the question they may ask.
    run_setup: run_setup::RunSetup,
    /// The Anúncios tab: the library, the one chosen, its draft, and how each one shows.
    announce: announce::AnnounceSheet,
    /// The section the library panels add to (`None`: loose).
    library_target: Option<ItemId>,
    /// What the library panels (Músicas, Slides, Mídia, Anúncios) keep between frames.
    library_panel: library_panel::LibraryPanel,
    /// The section autoplay that is on, if any. Not saved: a restart starts with none.
    section_auto: Option<section_autoplay::Running>,
    items: Vec<RunItem>,
    summaries: Vec<SongSummary>,
    song_search: song_search::SongSearch,
    /// Changes when a stored file joins, leaves or gets its size: what Mídia was listed from.
    media_serial: u64,
    search: String,
    selection: Option<Selection>,
    shown: Option<Shown>,
    live: Option<ItemId>,
    /// Song on the output. Stays put when the operator selects something else.
    live_song: Option<Song>,
    /// Header toggle "Modo prévia", saved with the session.
    preview_mode: bool,
    /// Everything the operator set on the new screen, and what was last written. The visibility
    /// flags' preview is copied from [`Self::preview_mode`] each frame.
    ui: ui_state::UiStore,
    /// Floating panels that are open.
    floating: view::Floating,
    /// Slide on the preview monitor. Drawn only while [`Self::preview_mode`] is on.
    preview: Option<PreviewSlide>,
    /// Last session written. A frame that changes nothing does not write again.
    saved: Option<SessionState>,
    /// Session and screen-state writes go to this thread, so a frame never waits for SQLite.
    writer: db_writer::DbWriter,
    /// Copies picked and dropped files into the library beside the window.
    imports: imports::Imports,
    /// The still picture of a fundo animado being painted.
    making: Option<make_from::Making>,
    /// The export running is a video for the library.
    making_video: bool,
    copying_out: Option<make_from::CopyingOut>,
    /// The fundo animado the picture and the video in the making are of.
    image_of: u64,
    video_of: u64,
    /// Paints the shipped stills beside the window.
    generated: generated::GeneratedStills,
    /// Run templates and runs the Roteiro page read last.
    setup_reads: Option<run_setup::SetupReads>,
    notice: notices::Notices,
    /// Images, videos and decks opened from the library without a row in the run order: the
    /// one in the centre and the one on air.
    outside_rows: Vec<patmos_library::RunItem>,
    /// The pointer was on the notice bar in the last frame.
    notice_hovered: bool,
    /// The notice bar offers "Mostrar na pasta" for the last finished export.
    export_folder_notice: bool,
    /// Undo steps, newest last. Memory only: not saved. Opening another run order drops every
    /// step except a discarded fundo draft.
    undo: Vec<undo::UndoStep>,
    /// The item and the deck before a shared edit, for "Só neste roteiro".
    deck_copy: Option<(ItemId, patmos_library::DeckCapture)>,
    /// What the notice bar's "Desfazer" does, when it offers one.
    undo_offer: Option<undo::UndoOffer>,
    /// The recording just left with marks, for the notice's "Desfazer".
    discarded_recording: Option<recording::RecordingSession>,
    /// What the wall held when Congelar was turned on; the bar and the cards mark it.
    frozen_mark: Option<FrozenMark>,
    /// The notice text that offered "Desfazer". A later notice hides the action.
    undo_notice: Option<String>,
    /// The notice bar offers "Voltar ao ar" after a crash.
    crash_offer: bool,
    /// The item the crash notice would put back.
    crash: Option<crate::session::CrashOffer>,
    /// The `--background` error was closed. It stays hidden until the next start.
    background_error_hidden: bool,
    import_report: Option<crate::session::ImportWords>,
    import_open: bool,
    events: Vec<Event>,
    /// Song waiting for the delete confirmation.
    pending_delete: Option<SongId>,
    /// Closing was asked while something is on air.
    close_asked: bool,
    /// The updater already asked, so the next close is not asked again.
    close_allowed: bool,
    /// "Editar arranjo". Closed when `None`.
    /// The song editor page, while it is open.
    /// The song page, while it is open.
    song_page: Option<song_page::SongPage>,
    /// "Nova música" while its page is open.
    new_song: Option<new_song::NewSong>,
    edit_file: Option<edit_file::EditFile>,
    edit_deck: Option<edit_deck::EditDeck>,
    /// The fundo page opened the editor, and closes it. Holds the topic it came from.
    edit_fundo: Option<Option<view::Topic>>,
    compare: Option<compare::Compare>,
    /// The page over the middle column. Not saved itself: a song draft kept across a restart
    /// opens the song page again.
    page: Option<view::Page>,
    /// The text field that had the keyboard at the end of the last frame. egui takes it away as
    /// Esc arrives, before this window reads the key.
    field_before: Option<TextField>,
    /// Where the page over the middle column was drawn, while one is open.
    panel_rect: Option<egui::Rect>,
    /// Esc was pressed in a field of a sheet or page: it leaves on the next frame.
    leaving: bool,
    /// In-place slide editor. `None` when no row is open.
    slide_edit: Option<SlideEdit>,
    /// Ctrl+F asked for the library search on this frame.
    focus_search: bool,
    /// The word in the search field under the slide cards of the new interface.
    slide_search: String,
    /// The song the slide search was opened on. It is closed for any other.
    slide_find: Option<Selection>,
    slide_find_focus: bool,
    /// The slide the search went to.
    slide_found: Option<usize>,
    media: Vec<Media>,
    event_background: Option<MediaId>,
    item_backgrounds: HashMap<ItemId, MediaId>,
    /// Songs with a background of their own, kept by the library for every run order.
    song_backgrounds: HashMap<patmos_library::SongId, patmos_library::SongBackground>,
    /// The fundo animado look an item wears as its own. Never both this and a file above, and
    /// neither outlives the session.
    item_looks: HashMap<ItemId, u64>,
    /// "Fundo desta música…" was picked: the next tile clicked in Fundos is that song's own.
    bg_choosing: Option<Choosing>,
    /// One media in front of every item. `None` follows the chain. Cleared on event switch.
    background_override: Option<MediaId>,
    /// The playlists of the backgrounds panel and who is in each.
    bg_lists: backgrounds_panel::BackgroundLists,
    /// The Fundos search. Memory only: a restart starts empty. Stays when the tab or playlist changes.
    bg_search: String,
    /// Fundos fills the middle column. Memory only: a restart starts docked.
    bg_expanded: bool,
    /// Where the operator put Programa.
    programa: view::Programa,
    /// The player opened by "Pré-visualizar" on a background video.
    bg_preview: Option<backgrounds_panel::BackgroundPreview>,
    find_any: find_any::FindAny,
    /// The fundo before the one the search used, while its notice offers it back.
    used_fundo: Option<undo::FundoBefore>,
    /// A file taken out of its last playlist while it was the override, waiting to be given back.
    bg_orphaned: Option<MediaId>,
    thumbs: ThumbnailPump,
    thumb_textures: HashMap<MediaId, egui::TextureHandle>,
    /// Main colours of each thumbnail, kept next to the texture. Memory only.
    thumb_colours: HashMap<MediaId, Vec<fundo_search::Colour>>,
    thumb_failed: HashSet<MediaId>,
    /// The colour chosen from the Fundos colour button. Memory only.
    bg_colour: Option<fundo_search::Colour>,
    /// The bytes (SHA-256) of every video exported from a fundo animado, for "Criados".
    made_videos: std::collections::HashSet<String>,
    /// Full-size image backgrounds. At most eight; the oldest is dropped.
    decoded: BackgroundCache,
    background_pump: BackgroundPump,
    /// Decoded backgrounds already on the GPU, for the turn or two until egui can show them.
    waiting_stills: still_texture::WaitingStills,
    /// A failed full-size decode is not retried. Black stands in.
    background_failed: HashSet<MediaId>,
    /// Media waiting for the delete confirmation.
    pending_delete_media: Option<MediaId>,
    /// Saved looks and which event and item use them.
    templates: TemplateStore,
    /// The text models sheet of the new interface, while it is open.
    text_models: Option<template_editor::TemplateEditor>,
    /// The default text model of the selected song (D5), read again when a model or a song
    /// changes.
    song_model: Option<TemplateId>,
    /// `max_lines` the live playback was built with.
    live_lines: usize,
    /// `max_lines` the slide list was built with.
    shown_lines: usize,
    /// Timing the live item plays. Empty when nothing is live.
    live_timing: Timing,
    /// Timing of the slide list, for the selection's arrangement.
    shown_timing: Timing,
    /// Timings read from the library, by scope. A frame reads these, not SQLite. Cleared when
    /// a timing is written and when the run order or the songs are read again.
    timing_cache: HashMap<(SongId, Option<ItemId>), Timing>,
    /// Effective `max_lines` last frame, so a template change can prune.
    line_counts: Vec<(Option<ItemId>, usize)>,
    /// "Gravar tempos". Replaces the right column. Closed when `None`.
    recording: Option<recording::RecordingSession>,
    /// At most two background videos. The preview monitor does not use them.
    videos: videos::VideoBackgrounds,
    /// The live video item's handle. Textures live in [`Shared`].
    live_videos: live_video::LiveVideos,
    /// Notices a projector that stopped painting.
    output_watch: output_watch::OutputWatch,
    /// Device, volume and mute for a live video. Background videos do not use this.
    sound: sound::SoundSettings,
    /// "Desfazer" of the pages of Configurações.
    settings_undo: settings_undo::SettingsUndo,
    announce_undo: Vec<announce_undo::Kept>,
    updates: updates::Updates,
    backup: backup::Backup,
    /// Address, token and church for reading Emet. The token stays in the library.
    emet: emet::Emet,
    /// A slider, mute or device change still needs writing to the settings table.
    sound_dirty: bool,
    /// mpv's device list, filled on a worker thread.
    audio_devices: sound::AudioDevices,
    /// The item that was live while a new video opens. Put back if that open fails.
    parked: Option<live_video::ParkedLive>,
    /// A crash-restored video opens paused until its handle arrives.
    restore_paused: bool,
    /// Seek-bar drag, so the playhead does not jump back before the handle reports it.
    video_seek: Option<(ItemId, u64)>,
    /// A video whose own volume changed and is not yet written to the library.
    video_volume_dirty: Option<ItemId>,
    /// Rename a deck, or type a custom per-image interval.
    deck_prompt: Option<deck::DeckPrompt>,
    /// One Windows file dialog in flight. The receiver is polled from the UI thread.
    file_dialog: file_dialog::DialogSlot,
    /// Rename a song, video, image or announcement. Not saved.
    name_prompt: Option<item_rename::NamePrompt>,
    /// `<data dir>/patmos.log`, revealed from Atualizações. `None` without a data directory.
    log_path: Option<std::path::PathBuf>,
}

impl PatmosApp {
    /// The bar becomes the window's title strip and the menus move to the system menu bar.
    /// Only for a window with a full-size content view. Call on the main thread, once the
    /// window exists.
    #[must_use]
    pub fn with_title_strip(mut self, ctx: &egui::Context) -> Self {
        self.native_menu = native_menu::NativeMenu::install(&self.tr, ctx);
        self.title_strip = true;
        self
    }

    /// The operator window has no system frame. The bar becomes the title bar, with minimise,
    /// maximise and close at its right end, and the window edges resize it.
    #[must_use]
    pub fn with_custom_frame(mut self) -> Self {
        self.custom_frame = true;
        self
    }

    /// Tells the operator when no projector is there. The output stays off the operator's screen.
    #[must_use]
    pub fn with_output_mode(mut self, mode: OutputMode) -> Self {
        if mode == OutputMode::WindowedNoMonitor && !self.program_only() {
            self.notice.problem(self.tr.t("notice-one-screen"));
        }
        self
    }

    /// Where the log file is, for "Abrir arquivo de registro".
    #[must_use]
    pub fn with_log_path(mut self, path: Option<std::path::PathBuf>) -> Self {
        self.log_path = path;
        self
    }

    /// `--output-monitor N` wins over the saved screen for this launch.
    #[must_use]
    pub fn with_output_monitor_flag(mut self) -> Self {
        self.monitor_from_flag = true;
        self.program_only_chosen = false;
        self
    }

    /// Shows the output through `projector`. `None` keeps the deferred viewport.
    #[must_use]
    pub fn with_projector(mut self, projector: Option<Arc<ProjectorLink>>) -> Self {
        self.projector = projector;
        self.stall_test = stall_test::StallTest::from_env(&self.output_frames);
        self
    }

    /// eframe runs only [`eframe::App::logic`] for a covered or minimized window, unless a child
    /// viewport of it is visible. The old output window was one; the projector's own window is
    /// not. Without this, F7, the phone remote, autoplay and new backgrounds would wait until
    /// someone uncovers the operator window. Asks once: this also runs before every full pass.
    fn ask_for_hidden_ui(&mut self, ctx: &egui::Context) {
        if self.works_hidden(ctx) && !self.hidden_ui_asked {
            self.hidden_ui_asked = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    /// One request is good for one pass. This is the one for the next wake.
    fn renew_hidden_ui(&mut self, ctx: &egui::Context) {
        self.hidden_ui_asked = self.works_hidden(ctx);
        if self.hidden_ui_asked {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
    }

    fn works_hidden(&self, ctx: &egui::Context) -> bool {
        self.projector
            .as_ref()
            .is_some_and(|link| !link.has_failed())
            && ctx.input(|input| input.viewport().visible() == Some(false))
    }

    /// The link to the output window with its own thread, while that is how the output is shown.
    pub(in crate::app) fn own_projector(&self) -> Option<&Arc<ProjectorLink>> {
        self.projector
            .as_ref()
            .filter(|link| self.gpu.is_some() && !link.has_failed())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        background: Background,
        monitor: usize,
        windowed: bool,
        windowed_size: [f32; 2],
        tr: Tr,
        session: Session,
        start_auto: bool,
    ) -> Self {
        let (events, library_error) = match session.library.events() {
            Ok(events) => (events, None),
            Err(err) => (vec![session.event.clone()], Some(library_notice(&tr, &err))),
        };
        let (templates, template_error) =
            match TemplateStore::load(&session.library, session.event.id, &session.items) {
                Ok(store) => (store, None),
                Err(err) => (TemplateStore::empty(), Some(library_notice(&tr, &err))),
            };
        let ui = ui_state::UiStore::load(&session.library, session.preview_mode);
        let setting = |key| session.library.setting(key).ok().flatten();
        let programa = view::Programa {
            place: setting("ui_programa")
                .map(|text| view::ProgramaPlace::parse(&text))
                .unwrap_or_default(),
            window: setting("ui_programa_window").and_then(|text| view::parse_window(&text)),
            closed: false,
        };
        let made_videos = backgrounds_panel::made_videos(&session.library);
        // Off by default: the output starts empty, and what was live at close stays off it.
        let resume = ui.state.resume_live;
        let live_item = session
            .restored
            .as_ref()
            .filter(|_| resume)
            .map(|restored| restored.item());
        let outside = live_item.and_then(|item| outside::saved(&session.library, item));
        let resolved = match &outside {
            Some(song) => templates.resolve_selection(None, song.model),
            None => templates.resolve(live_item),
        };
        let max_lines = resolved.template.max_lines;
        let template_key = resolved.key;
        let Session {
            library,
            event,
            items,
            summaries,
            restored,
            notice: recovery_notice,
            preview_mode,
            background_override,
            clean_close,
            crash,
        } = session;
        let restored = restored.filter(|_| resume);
        let crash = crash.filter(|offer| {
            !clean_close && (!resume || matches!(offer.live, crate::session::CrashLive::Video))
        });
        let crash_offer = crash.is_some();
        let crash_notice = crash.as_ref().map(|offer| crash_notice(&tr, offer));
        let notice = recovery_notice
            .filter(|_| resume)
            .map(|reason| tr.t(reason.fluent_id()));
        let mut notice_queue = notices::Notices::default();
        // The last one put shows first.
        for text in [template_error, library_error, crash_notice, notice]
            .into_iter()
            .flatten()
        {
            notice_queue.problem(text);
        }
        let (live, selection, shown, mut live_state, _) = restored_start(restored, max_lines);
        let live_song = live.and_then(|_| shown.as_ref().map(|shown| shown.song.clone()));
        let restore_paused =
            restored_video_starts_paused(matches!(live_state, Some(Live::Video { .. })));
        let media_dir = library.media_dir();
        let library = Arc::new(Mutex::new(library));
        let audio_devices = sound::AudioDevices::new();
        let sound = sound::SoundSettings::load(&lock_library(&library));
        let updates = updates::Updates::load(&lock_library(&library));
        let language = lock_library(&library)
            .setting(crate::language::KEY)
            .ok()
            .flatten()
            .unwrap_or_else(|| tr.lang().to_owned());
        let emet = emet::Emet::load(&mut lock_library(&library));
        let mut live_videos = live_video::LiveVideos::new();
        live_videos.apply_sound(sound.audible_volume(), &sound.audio_output());
        let remote = RemoteDesk::new(Arc::clone(&library));
        let obs_settings = obs::load_settings(&lock_library(&library));
        let obs_port_text = obs_settings.port.to_string();
        let obs_client = patmos_obs::ObsClient::start(obs_settings.clone());
        let obs_saved = obs_settings.clone();
        let (obs_media_input, obs_scene_during, obs_scene_after) =
            obs::load_playback(&lock_library(&library));
        let obs_playback_saved = (
            obs_media_input.clone(),
            obs_scene_during.clone(),
            obs_scene_after.clone(),
        );
        if let Some(live_state) = live_state.as_mut() {
            live_state.set_template(template_key);
        }
        let output = live_state
            .as_ref()
            .map(Live::output)
            .unwrap_or(OutputState::Black);
        let floating = {
            let saved = &ui.state.floating;
            view::Floating::from_names(saved.topic.as_deref(), saved.sheet.as_deref())
        };
        let (announce, announce_draft_lost) = Self::load_announce_sheet(
            &lock_library(&library),
            ui.state.draft_announcement.as_ref(),
        );
        let backdrop = crate::backdrop::State::load(&lock_library(&library));
        let mut app = Self {
            gpu: None,
            floating,
            shared: Arc::new(Mutex::new(Shared {
                live: live_state.clone(),
                video_frames: HashMap::new(),
                video_commands: Vec::new(),
                fade: settled_output(output.clone(), Instant::now()),
                pending: None,
                stats: FrameStats::new(),
                last_delay: None,
                monitor,
                lyric_fade_ms: ui.state.lyric_leg_ms(),
                test_pattern: false,
                output_size: None,
                keys_blocked: false,
                state_dirty: false,
                auto: AutoMode::new(),
                remote_dirty: false,
                on_air: patmos_core::announce::OnAirSet::new(),
                frozen: resume && ui.state.frozen.is_some(),
                held: live_state
                    .as_ref()
                    .map(Live::picture)
                    .unwrap_or(OutputState::Black),
                idle_black: false,
                black_waiting: false,
                section_autoplay: false,
                stop_section_autoplay: false,
                toggle_projection: false,
                reset_show: false,
                output_painted_at: None,
                output_awake: false,
            })),
            output_frames: Arc::default(),
            projector: None,
            hidden_ui_asked: false,
            stall_test: None,
            background,
            backdrop,
            backdrop_shown: std::sync::Mutex::default(),
            fundo_sheet: false,
            windowed,
            windowed_size,
            screens: Vec::new(),
            saved_screen: None,
            operator_screen: None,
            monitor_from_flag: false,
            program_only_chosen: false,
            awaiting_church_screen: false,
            church_offer: None,
            saw_screens: false,
            projection_toggles: 0,
            awake: crate::awake::KeepAwake::system(),
            native_menu: None,
            title_strip: false,
            custom_frame: false,
            updates,
            backup: backup::Backup::default(),
            language,
            emet,
            output_id: egui::ViewportId::from_hash_of(OUTPUT_VIEWPORT),
            tr,
            writer: db_writer::DbWriter::start(Arc::clone(&library)),
            imports: imports::Imports::start(Arc::clone(&library)),
            making: None,
            making_video: false,
            copying_out: None,
            image_of: 0,
            video_of: 0,
            generated: generated::GeneratedStills::new(),
            setup_reads: None,
            library,
            media_pick: patmos_core::Pick::default(),
            media_list: None,
            remote,
            obs_client,
            obs_settings,
            obs_saved,
            obs_port_text,
            obs_media_input,
            obs_scene_during,
            obs_scene_after,
            obs_playback_saved,
            obs_test_until: None,
            event,
            run_locked: false,
            run_missing_fixed: Vec::new(),
            fixed_check: false,
            outside: None,
            run_checks: Vec::new(),
            run_template: None,
            run_pending: None,
            run_pick: patmos_core::Pick::default(),
            run_name_edit: None,
            ready: ready::Ready::new(),
            sound_test: None,
            run_reveal: None,
            run_new_section: None,
            run_setup: run_setup::RunSetup::default(),
            announce,
            library_target: None,
            library_panel: library_panel::LibraryPanel::default(),
            section_auto: None,
            items,
            song_search: song_search::SongSearch::new(&summaries),
            media_serial: 0,
            summaries,
            search: String::new(),
            selection,
            shown,
            live,
            live_song,
            preview_mode,
            ui,
            preview: None,
            saved: None,
            notice: notice_queue,
            notice_hovered: false,
            outside_rows: Vec::new(),
            export_folder_notice: false,
            undo: Vec::new(),
            deck_copy: None,
            undo_offer: None,
            discarded_recording: None,
            frozen_mark: None,
            undo_notice: None,
            crash_offer,
            crash,
            background_error_hidden: false,
            import_report: None,
            import_open: false,
            events,
            pending_delete: None,
            close_asked: false,
            close_allowed: false,
            song_page: None,
            new_song: None,
            edit_file: None,
            edit_deck: None,
            edit_fundo: None,
            compare: None,
            page: None,
            field_before: None,
            panel_rect: None,
            leaving: false,
            slide_edit: None,
            focus_search: false,
            slide_search: String::new(),
            slide_find: None,
            slide_find_focus: false,
            slide_found: None,
            media: Vec::new(),
            event_background: None,
            item_backgrounds: HashMap::new(),
            song_backgrounds: HashMap::new(),
            item_looks: HashMap::new(),
            bg_choosing: None,
            background_override,
            bg_lists: backgrounds_panel::BackgroundLists::default(),
            bg_search: String::new(),
            bg_expanded: false,
            programa,
            bg_preview: None,
            find_any: find_any::FindAny::default(),
            used_fundo: None,
            bg_orphaned: None,
            thumbs: ThumbnailPump::start(),
            thumb_textures: HashMap::new(),
            thumb_colours: HashMap::new(),
            thumb_failed: HashSet::new(),
            bg_colour: None,
            made_videos,
            decoded: BackgroundCache::new(),
            background_pump: BackgroundPump::start(),
            waiting_stills: still_texture::WaitingStills::default(),
            background_failed: HashSet::new(),
            pending_delete_media: None,
            templates,
            text_models: None,
            song_model: None,
            live_lines: max_lines,
            shown_lines: max_lines,
            live_timing: Timing::default(),
            shown_timing: Timing::default(),
            timing_cache: HashMap::new(),
            line_counts: Vec::new(),
            recording: None,
            videos: videos::VideoBackgrounds::new(media_dir),
            live_videos,
            output_watch: output_watch::OutputWatch::default(),
            sound,
            settings_undo: Default::default(),
            announce_undo: Vec::new(),
            sound_dirty: false,
            audio_devices,
            parked: None,
            restore_paused,
            video_seek: None,
            video_volume_dirty: None,
            deck_prompt: None,
            file_dialog: file_dialog::DialogSlot::new(),
            name_prompt: None,
            log_path: None,
        };
        // A frame that changes nothing must not write. A new event is already saved;
        // a restored session is written again only after the operator changes it.
        app.reload_run_meta();
        app.saved = Some(app.session_state());
        // This run is unclean until on_exit writes the mark.
        app.writer.set_setting("clean_close", "0".to_owned());
        app.line_counts = app.lines_signature();
        let lost = app.restore_open();
        let draft_lost = app.ui.draft_unreadable() || announce_draft_lost;
        let reason = lost.or(draft_lost.then_some("recovery-draft-lost"));
        if let Some(reason) = reason {
            app.notice.problem(app.tr.t(reason));
        }
        app.refresh_timings();
        if start_auto {
            app.arm_auto(Instant::now());
        }
        if let Err(err) = app.refresh_media() {
            app.notice.problem(library_notice(&app.tr, &err));
        }
        app.load_saved_screen();
        app.videos.enqueue_probes(&app.media);
        // Opens an mpv core, so it stays off this thread. The popup polls the list.
        app.audio_devices.request();
        // The first frame is already this picture. A library image may still be decoding;
        // until it arrives the painter paints black for that same key.
        app.settle_background();
        app.sync_awake();
        app.say_where_the_old_library_is();
        app
    }
}
impl eframe::App for PatmosApp {
    /// The last session and screen state reach the database before the process ends.
    fn on_exit(&mut self) {
        self.awake.close();
        if let Some(projector) = &self.projector {
            projector.hide();
        }
        self.persist();
        self.persist_ui();
        self.writer.set_setting("clean_close", "1".to_owned());
        self.writer.flush();
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ask_for_hidden_ui(ctx);
        self.pump_generated(ctx);
        self.sync_awake();
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let _slow = output_watch::SlowFrame::operator();
        // Before this frame's input: F5 on the output window froze what is live now.
        self.sync_frozen_mark();
        self.renew_hidden_ui(ui.ctx());
        if self.gpu.is_none()
            && let Some(state) = frame.wgpu_render_state()
        {
            crate::gpu_gate::survive_busy_configures(&state.device);
            self.gpu = Some(state.clone());
            self.live_videos.use_gpu(state);
            self.backdrop.use_gpu(state, self.picture_wake(ui.ctx()));
        }
        self.note_operator_screen(frame);
        self.poll_screens(ui.ctx());
        self.sync_awake();
        self.drive_stall_test(ui.ctx());
        self.poll_making(ui.ctx());
        // The dialog thread posts here. Apply it before this frame draws.
        self.poll_file_dialog();
        self.poll_backup(ui.ctx());
        self.pump_imports(ui.ctx());
        self.pump_generated(ui.ctx());
        self.backdrop.poll_export();
        self.note_made_video();
        self.poll_made_video();
        self.offer_finished_export();
        // The operator is a normal window, so a restore only un-minimizes it.
        let minimized = ui.input(|input| input.viewport().minimized == Some(true));
        for command in restore_commands(minimized, false) {
            ui.ctx().send_viewport_cmd(command);
        }
        self.handle_close_request(ui);
        // The run order takes its own drops while it draws.
        let free = !self.modal_open() && self.bg_preview.is_none() && !something_on_top(ui.ctx());
        self.find_any_keys(ui, free);
        self.close_floating_on_escape(ui);
        self.release_closed_media_list();
        self.pump_thumbs(ui.ctx());
        self.pump_backgrounds(ui.ctx());
        self.pump_updates(ui.ctx());
        self.pump_emet(ui.ctx());
        self.sync_templates(ui.ctx());
        self.refresh_timings();
        self.boot_remote(ui.ctx());
        self.drain_remote_commands(ui.ctx());
        self.sync_background(ui.ctx());
        let text_focused = ui.ctx().text_edit_focused();
        let popup = something_on_top(ui.ctx());
        let modal = self.modal_open();
        // The search over everything has a text field, but it stops no key of the output.
        let finding = self.find_any.open;
        let blocked = self.commands_blocked(text_focused && !finding, popup);
        // A frame that opens or closes the view still keeps the output idle: the key that
        // ended the session must not also move the projector.
        let recording_open = self.recording.is_some();
        with_shared(&self.shared, |shared| {
            shared.keys_blocked = blocked || recording_open;
        });
        if !modal && !popup {
            self.find_on_key(ui);
            // Before the slide keys: ← and → are the grid's once ↑, ↓ or Tab entered it.
            patmos_kit::arrows::take(ui.ctx());
        }
        self.handle_recording_keys(ui, blocked);
        self.drive_recording(ui.ctx());
        // F3 blacks or restores in every state, before a text field, a dialog or a menu sees it.
        if keys::take_black(ui) {
            apply_command(&self.shared, Command::ToggleBlack, ui.ctx(), self.output_id);
        }
        // Alt + ↓ / ↑, and Page Down / Up in a text box, move the live song even while a text
        // box has the focus (05-song/05). Not under a modal, a menu or a floating panel.
        let free = !self.commands_blocked(false, popup);
        if free {
            let video_live = with_shared(&self.shared, |shared| {
                matches!(shared.live, Some(Live::Video { .. }))
            });
            let slide_keys = keys::take_slide_keys(ui, video_live);
            if recording::output_accepts_commands(recording_open, false, self.output_on_air()) {
                for command in slide_keys {
                    apply_command(&self.shared, command, ui.ctx(), self.output_id);
                }
            }
        }
        // Consume command keys even while a modal or menu is open, so the slide list cannot
        // scroll with them. A text edit keeps the keys. Escape stays available to close the modal.
        if !text_focused || finding {
            let video_live = with_shared(&self.shared, |shared| {
                matches!(shared.live, Some(Live::Video { .. }))
            });
            let actions = if finding {
                keys::take_f_keys(ui, video_live)
            } else {
                take_commands(ui, !modal && !popup, video_live)
            };
            let accept =
                recording::output_accepts_commands(recording_open, blocked, self.output_on_air());
            for action in actions {
                match action {
                    keys::KeyAction::Command(command) if accept => {
                        apply_command(&self.shared, command, ui.ctx(), self.output_id);
                    }
                    keys::KeyAction::Video(command) if accept => {
                        live_video::push_video_command(&self.shared, command);
                        ui.ctx().request_repaint();
                        ui.ctx().request_repaint_of(self.output_id);
                    }
                    keys::KeyAction::Auto if !blocked && !recording_open => {
                        self.toggle_auto_at(ui.ctx(), Instant::now());
                    }
                    keys::KeyAction::StopAnnouncements if !blocked && !recording_open => {
                        self.stop_announcements(ui.ctx());
                    }
                    keys::KeyAction::Freeze if !blocked && !recording_open => {
                        self.toggle_freeze(ui.ctx());
                    }
                    keys::KeyAction::Shortcuts if !blocked && !recording_open => {
                        self.toggle_shortcuts();
                    }
                    keys::KeyAction::ToggleProjection if !blocked && !recording_open => {
                        self.toggle_projection();
                    }
                    keys::KeyAction::OpenItem { forward }
                        if !blocked && self.recording.is_none() =>
                    {
                        self.open_step(forward, ui.ctx());
                    }
                    keys::KeyAction::Reset if !blocked && !recording_open => {
                        self.reset_presentation(ui.ctx());
                    }
                    keys::KeyAction::SelectAll if !blocked && !recording_open => {
                        self.select_all_media();
                    }
                    // Enter on the open centre. With nothing selected this picks a card
                    // and does not call `on_air`; a selected card goes through it.
                    keys::KeyAction::Centre if !blocked && self.recording.is_none() => {
                        self.enter_centre(ui.ctx());
                    }
                    _ => {}
                }
            }
        }
        // F7 on the output window arrived last frame. This window owns the viewport.
        let toggle_from_output = with_shared(&self.shared, |shared| {
            std::mem::take(&mut shared.toggle_projection)
        });
        if toggle_from_output && !blocked && !recording_open {
            self.toggle_projection();
        }
        // F8 on the output window arrived last frame. This window owns the undo stack.
        let reset_from_output = with_shared(&self.shared, |shared| {
            std::mem::take(&mut shared.reset_show)
        });
        if reset_from_output && !blocked && !recording_open {
            self.reset_presentation(ui.ctx());
        }

        let (position, fade, output_size) = with_shared(&self.shared, |shared| {
            let position = match &shared.live {
                Some(Live::Song(playback)) => Some(playback.position()),
                Some(Live::Deck(deck)) => Some(deck.position()),
                Some(Live::Video { .. } | Live::Background { .. }) | None => None,
            };
            (position, shared.fade.clone(), shared.output_size)
        });

        let frozen = with_shared(&self.shared, |shared| shared.frozen);
        self.backdrop.sync_hold(frozen, Instant::now());
        self.new_frame(ui, output_size, position);

        // The live monitor advances through a fade on its own, even when the output viewport is
        // not being redrawn (minimised, occluded or being recreated). The generated background
        // moves while a lyric slide is up, while its page is open, and while the Fundo sheet is.
        self.keep_backdrop_moving(ui.ctx(), &fade);

        self.sync_templates(ui.ctx());
        self.sync_background(ui.ctx());
        self.request_backgrounds(ui.ctx());
        self.refresh_timings();
        with_shared(&self.shared, |shared| {
            // A panel opened or closed in this frame counts now, not at the next one.
            shared.keys_blocked = self.commands_blocked(text_focused, popup)
                || recording_open
                || self.recording.is_some();
        });
        self.drive_recording(ui.ctx());
        self.drive_auto(ui.ctx());
        self.drive_section_autoplay(ui.ctx());
        self.pump_videos(ui.ctx());
        self.pump_live_video(ui.ctx());
        // Off: do not create the window, so the projector is free. The live picture stays.
        if self.church_sees_output() && !self.program_only() {
            self.show_output(ui.ctx(), &fade);
        } else {
            if let Some(projector) = &self.projector {
                projector.hide();
            }
            self.output_frames.clear();
            let _ = self.backdrop.take_output_wake();
            // The next window starts from nothing: the time it was off is not a stall.
            with_shared(&self.shared, |shared| {
                shared.output_painted_at = None;
                shared.output_awake = false;
            });
        }

        self.pump_writes();
        let dirty = with_shared(&self.shared, |shared| shared.state_dirty);
        if dirty {
            self.persist();
        }
        self.sync_remote(ui.ctx());
        // The dialog was opened during this frame, or it is still open. A quiet window
        // would otherwise wait in winit and the choice would sit in the channel.
        self.wake_file_dialog(ui.ctx());
        atlas::watch(ui.ctx(), "operator");
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }
}

impl PatmosApp {
    /// Publishes the picture and keeps the output window up with it.
    fn show_output(&mut self, ctx: &egui::Context, fade: &patmos_core::Fade) {
        let output_id = self.output_id;
        let monitor = with_shared(&self.shared, |shared| shared.monitor);
        let title = self.tr.t("output-title");
        let builder = output_builder(monitor, self.windowed, self.windowed_size, &title);
        let moving = self.backdrop.output_moves(fade);
        let changed = self.backdrop.take_output_wake();
        self.publish_output(ctx);
        let shared = Arc::clone(&self.shared);
        let frames = Arc::clone(&self.output_frames);
        if let (Some(projector), Some(gpu)) = (self.own_projector(), &self.gpu) {
            projector.show(builder, || projector::Source {
                gpu: gpu.clone(),
                ctx: ctx.clone(),
                shared,
                frames,
                output_id,
            });
        } else {
            if with_shared(&self.shared, |shared| shared.output_painted_at.is_none()) {
                crate::gpu_gate::expect_new_surface();
            }
            let gpu = self.gpu.clone();
            ctx.show_viewport_deferred(output_id, builder, move |ui, _class| {
                output_frame::output_viewport(ui, &shared, &frames, output_id, gpu.as_ref());
            });
        }
        // The output only keeps itself awake after a frame that was already moving.
        // Turning the layer on, putting a recipe live, or freezing needs this window
        // to schedule the projector, or it stays on the previous still.
        if moving || changed {
            ctx.request_repaint_of(output_id);
        }
        self.watch_output(ctx, moving || changed);
    }

    /// New regions. The keys, pumps, output viewport, persistence and remote stay in [`Self::ui`].
    fn new_frame(
        &mut self,
        ui: &mut egui::Ui,
        output_size: Option<[u32; 2]>,
        position: Option<Position>,
    ) {
        self.settle_middle_column();
        // Opening a page, a topic or a recording closes expanded; leaving them does not restore it.
        if self.page.is_some() || self.recording.is_some() || self.floating.topic().is_some() {
            self.bg_expanded = false;
        }
        self.ui.follow_height(ui.max_rect().height());
        let mut visibility = self.ui.state.visibility;
        visibility.preview = self.preview_mode;
        // Recording takes the whole centre; every other editor is a page or a floating panel.
        let centre = view::Centre {
            open: self.centre_open(),
            busy: if self.recording.is_some() {
                view::Busy::Recording
            } else {
                view::Busy::None
            },
            page: self.page.is_some(),
            fundos_expanded: self.bg_expanded
                && self.page.is_none()
                && self.recording.is_none()
                && self.floating.topic().is_none(),
        };
        self.sync_frozen_mark();
        let (title, place) = match &self.frozen_mark {
            Some(mark) => (mark.title.clone(), mark.place),
            None => (self.live_title(), self.live_place()),
        };
        let (kind, motion, auto_running, auto_mark, auto_left, clear) = self.output_snapshot();
        let live_heading = self.tr.t(if self.program_only() {
            "monitor-program-only"
        } else {
            "monitor-program"
        });
        let live_rows = self.live_rows_state();
        let badge = right_column::clear_badge(&self.tr, clear);
        let waiting = self.tr.t("monitor-auto-waiting");
        let auto_label = auto_left
            .filter(|_| matches!(auto_mark, view::AutoMark::Remaining(_)))
            .map(|left| {
                let ms = u32::try_from(left.as_millis()).unwrap_or(u32::MAX);
                auto_mode::format_auto_left(&self.tr, ms)
            })
            .unwrap_or_default();
        let now = ui.input(|input| input.time);
        let has_action = self.notice_action_label().is_some();
        if let Some(wait) = self.notice.tick(now, self.notice_hovered, has_action) {
            ui.ctx().request_repaint_after(wait);
        }
        let notice_count = (self.notice.len() > 1).then(|| {
            self.tr
                .t_args("notice-count", &[("total", self.notice.len().to_string())])
        });
        // The words stay while F3 still has something hidden.
        let black_waiting = with_shared(&self.shared, |shared| {
            shared.black_waiting &= shared::output_blacked(shared);
            shared.black_waiting
        })
        .then(|| self.tr.t("notice-black-waiting"));
        let notice = view::notice_line(
            self.notice.as_deref().or(black_waiting.as_deref()),
            self.background.error.as_deref(),
            self.background_error_hidden,
        )
        .map(|(text, warning)| (text.to_owned(), warning));
        let (notice_text, notice_warning) = match &notice {
            Some((text, warning)) => (Some(text.as_str()), *warning),
            None => (None, false),
        };
        let notice_action = self.notice_action_label();
        let progress = self.import_progress().or_else(|| self.backup_progress());
        self.settle_start();
        self.pump_ready(ui.ctx());
        self.poll_sound_test();
        self.settle_test_pattern(ui.ctx());
        let start_data = self.start_data();
        let settings = self.settings_page(ui.ctx());
        let plugins_open = matches!(settings, Some(view::SettingsPage::Plugins(_)));
        let fundo_sheet = self.fundo_sheet(ui.ctx(), plugins_open);
        self.sync_edit_fundo(ui.ctx());
        let edit_fundo_data = self.edit_fundo_data(ui.ctx());
        let fundo_dialog = fundo_sheet
            .as_ref()
            .or(edit_fundo_data.as_ref())
            .is_some_and(|page| {
                page.other.is_some()
                    || page.delete.is_some()
                    || page.picker.is_some()
                    || page.export_card.is_some()
            });
        let settings_nav = settings.as_ref().map(|_| self.settings_nav());
        let marks = self.settings_marks();
        let setup = self.setup_page();
        self.sync_text_models(ui.ctx());
        self.sync_song_page(ui.ctx());
        let song_page_data = self.song_page_data();
        self.sync_new_song();
        let new_song_data = self.new_song_data();
        self.sync_edit_file();
        let edit_file_data = self.edit_file_data();
        self.sync_edit_deck();
        let edit_deck_data = self.edit_deck_data();
        let edit_deck_pictures = edit_deck_data
            .as_ref()
            .map(edit_deck::EditDeckData::pictures)
            .unwrap_or_default();
        let edit_deck_library = edit_deck_data
            .as_ref()
            .and_then(edit_deck::EditDeckData::library);
        let compare_data = self.compare_data();
        let models_data = self.text_models_data(output_size);
        let library_data = self.library_data(ui.ctx());
        let announcements = with_shared(&self.shared, |shared| shared.on_air.entries().len());
        let controls = self.video_controls();
        let name_edit = self.run_name_edit.take().map(|id| id.0);
        if let Some(added) = self.run_reveal.take() {
            self.ui.state.visibility.panel = true;
            view::reveal_run_row(ui.ctx(), added.0);
        }
        let run_data = self.run_data();
        let run_rows = run_data.rows();
        let run_checks = run_data.checks();
        let ready_data = self.ready_data();
        let ready_problems = ready_data.problems();
        let position_ms = controls.as_ref().map(|controls| match self.video_seek {
            Some((id, ms)) if id == controls.item => ms,
            _ => controls.position_ms,
        });
        let video_state = controls.as_ref().map(|controls| view::VideoState {
            target: Some(view::VideoTarget {
                item: controls.item,
                live: controls.live,
                paused: controls.paused,
                ready: controls.ready,
                position_ms: position_ms.unwrap_or(0),
                duration_ms: controls.duration_ms,
                end: controls.end,
                volume: controls.volume,
            }),
            busy: centre.busy,
            recording: self.recording.is_some(),
        });
        let recording_data = self.recording_data();
        let song_data = self.song_centre_data(position);
        let song_chosen = song_data
            .as_ref()
            .and_then(song_centre::SongCentreData::chosen);
        let frozen = with_shared(&self.shared, |shared| shared.frozen);
        let frozen_label = self.tr.t("monitor-frozen");
        let live_background = self.live_background_name();
        let background = live_background.as_ref().map(|name| {
            self.tr
                .t_args("monitor-background", &[("name", name.clone())])
        });
        let backgrounds_data = self.backgrounds_data(ui.ctx());
        let background_tiles = backgrounds_data.tiles();
        let preview_sample = self.tr.t("bg-preview-sample");
        let projection_open = self.church_sees_output();
        self.pump_background_preview(ui.ctx());
        self.settle_orphaned_background(ui.ctx());
        let viewer_data = self.viewer_data(video_state, position);
        let viewer_cards = viewer_data
            .as_ref()
            .map(viewer::ViewerData::cards)
            .unwrap_or_default();
        let fundo_side = self.bg_expanded.then(|| self.plugins_page(ui.ctx()));
        let library_rows = library_data.as_ref().map(|data| self.library_rows(data));
        let add_in = self.open_is_outside().then(|| {
            let section = self
                .library_target
                .and_then(|target| {
                    self.items.iter().find_map(|item| match item {
                        RunItem::Section(section) if section.id == target && !section.special => {
                            Some(section.name.clone())
                        }
                        _ => None,
                    })
                })
                .unwrap_or_else(|| self.tr.t("new-song-end"));
            self.tr.t_args("lib-add-in", &[("section", section)])
        });
        let input = view::FrameIn {
            bar: view::BarState {
                kind,
                motion,
                auto_running,
                auto_mark,
                recording: self.recording.is_some(),
                next_item: self.item_step(true).is_some(),
                black: with_shared(&self.shared, |shared| shared::output_blacked(shared)),
                hide_text: clear.text,
                hide_background: clear.background,
                title: title.as_deref(),
                place,
                panel: visibility.panel,
                live_monitor: visibility.live_monitor,
                preview: visibility.preview,
                graph: visibility.graph,
                projection: self.church_sees_output(),
                projection_hidden: !projection_shown(self.projection_toggles),
                projector_gone: self.projector_gone(),
                // The core always holds one run order until a run order can be none.
                run_order: true,
                frozen,
                announcements,
                on_output: with_shared(&self.shared, |shared| shared::anything_on_output(shared)),
                wired: view::Wired {
                    auto: true,
                    freeze: true,
                    announce: true,
                },
                floating: self.floating,
                marks,
                native_menu: self.native_menu.is_some(),
                window_drag: self.title_strip || self.custom_frame,
                captions: self.custom_frame,
                left_inset: if self.title_strip {
                    view::LIGHTS_W
                } else {
                    0.0
                },
            },
            notice: notice_text,
            notice_warning: notice_warning || self.notice.is_problem(),
            notice_count: notice_count.as_deref(),
            add_in: add_in.as_deref(),
            fundo_side: fundo_side.as_ref(),
            programa: self.programa,
            notice_action: notice_action.as_deref(),
            progress: progress
                .as_ref()
                .map(|(text, fraction)| (text.as_str(), *fraction)),
            monitors: view::MonitorState {
                live_heading: &live_heading,
                live_badge: badge.as_deref(),
                frozen: frozen.then_some(frozen_label.as_str()),
                background: background.as_deref(),
                auto_mark,
                auto_label: &auto_label,
                waiting: &waiting,
                output_aspect: self.output_aspect(),
            },
            live_rows,
            viewer: viewer_data.as_ref().map(|data| data.state(&viewer_cards)),
            floating: self.floating,
            settings,
            settings_nav,
            settings_can_undo: !self.settings_undo.is_empty(),
            size_choice: self.ui.state.size,
            setup,
            fundo: fundo_sheet,
            text_models: models_data.as_ref().map(TextModelsData::state),
            dialog: self.modal_open() || fundo_dialog,
            library: library_rows.as_ref().map(library_panel::LibraryRows::state),
            page: self.page,
            song_page: song_page_data.as_ref().map(song_page::SongPageData::state),
            new_song: new_song_data.as_ref().map(new_song::NewSongData::state),
            edit_file: edit_file_data.as_ref().map(edit_file::EditFileData::state),
            edit_deck: edit_deck_data
                .as_ref()
                .map(|data| data.state(&edit_deck_pictures, edit_deck_library.as_deref())),
            edit_fundo: edit_fundo_data.as_ref(),
            compare: compare_data.as_ref().map(compare::CompareData::state),
            run_order: run_data.state(
                &run_rows,
                &run_checks,
                name_edit,
                ready_data.state(&ready_problems),
            ),
            open_item: match self.selection {
                Some(Selection::Item(id)) => Some(id.0),
                Some(Selection::Song(_)) | None => None,
            },
            song: song_data.as_ref().map(song_centre::SongCentreData::state),
            backgrounds: backgrounds_data.state(&background_tiles),
            find_any: self.find_any.state(self.run_locked),
            bg_preview: self.background_preview_state(&preview_sample),
            start: start_data.as_ref().map(start::StartData::state),
            recording: recording_data.as_ref().map(recording::RecordingData::state),
        };
        let painted = view::frame(ui, visibility, centre, &self.tr, &input);
        let mut projection_clicked = false;
        let ticks = view::Tick::ALL.map(|tick| (tick, view::tick_on(tick, &input.bar)));
        if let Some(rect) = painted.live_picture {
            self.paint_live_in(ui, rect, true, projection_open);
            let metrics = view::window_metrics(ui.max_rect().size(), self.ui.state.size);
            let hidden = input.bar.projection_hidden;
            let free = self.recording.is_none();
            if view::show_projection(ui, rect, metrics, &self.tr, hidden, free) {
                projection_clicked = true;
            }
        }
        if let Some(rect) = painted.viewer_frame {
            self.paint_live_in(ui, rect, false, true);
        }
        self.paint_song_pictures(ui, painted.song_pictures, song_chosen);
        // The floating Programa goes over the pictures painted above.
        let mut programa_asked = painted.programa;
        if let Some(at) = painted.floating_programa {
            let metrics = view::window_metrics(ui.max_rect().size(), self.ui.state.size);
            let window = view::show_programa(
                ui,
                &at,
                self.programa.window,
                metrics,
                &self.tr,
                &input.monitors,
            );
            programa_asked.extend(window.intents);
            if let Some(rect) = window.picture {
                self.paint_live_in(ui, rect, true, projection_open);
                let hidden = input.bar.projection_hidden;
                let free = self.recording.is_none();
                if view::show_projection(ui, rect, metrics, &self.tr, hidden, free) {
                    projection_clicked = true;
                }
            }
        }
        self.apply_programa(programa_asked);
        let mut actions = Vec::new();
        for intent in &painted.live_rows {
            match *intent {
                view::LiveRowsIntent::GoTo(row) => {
                    actions.push(Action::Command(Command::GoTo(row)))
                }
                view::LiveRowsIntent::PlayPause => {
                    actions.push(Action::Video(VideoCommand::PlayPause))
                }
            }
        }
        self.apply_background_intents(painted.backgrounds, &mut actions, ui.ctx());
        self.apply_settings(ui.ctx(), painted.fundo_side);
        self.apply_find_any(painted.find_any, ui.ctx());
        for intent in painted.bg_preview {
            match intent {
                view::PreviewIntent::Close => self.close_background_preview(),
            }
        }
        self.apply_recording_intents(painted.recording);
        self.apply_song_intents(painted.song, &mut actions);
        if self.custom_frame {
            window_edges::show(ui.ctx());
        }
        let native_pressed = match self.native_menu.as_mut() {
            Some(menu) => {
                menu.sync(&ticks);
                menu.pressed()
            }
            None => Vec::new(),
        };
        let projection = projection_clicked.then_some(view::Intent::ToggleProjection);
        for intent in painted
            .intents
            .into_iter()
            .chain(native_pressed)
            .chain(projection)
        {
            if self.floating.topic() == Some(view::Topic::Announcements)
                && matches!(
                    intent,
                    view::Intent::OpenTopic(topic) if topic != view::Topic::Announcements
                )
            {
                self.save_announcement_quietly();
            }
            if intent.open_panel(&mut self.floating) {
                continue;
            }
            match intent {
                view::Intent::Black => actions.push(Action::Command(Command::ToggleBlack)),
                view::Intent::HideText => actions.push(Action::Command(Command::ToggleClearText)),
                view::Intent::HideBackground => {
                    actions.push(Action::Command(Command::ToggleClearBackground));
                }
                view::Intent::Auto => actions.push(Action::ToggleAuto),
                view::Intent::Panel => self.toggle_flag(Flag::Panel),
                view::Intent::LiveMonitor => self.toggle_flag(Flag::Live),
                view::Intent::Preview => self.toggle_preview(),
                view::Intent::Graph => self.toggle_flag(Flag::Graph),
                view::Intent::StopAnnouncements => self.stop_announcements(ui.ctx()),
                view::Intent::Freeze => self.toggle_freeze(ui.ctx()),
                view::Intent::Reset => self.reset_presentation(ui.ctx()),
                view::Intent::ToggleProjection => self.toggle_projection(),
                view::Intent::Shortcuts => self.toggle_shortcuts(),
                view::Intent::Search => self.open_find_any(ui.ctx()),
                view::Intent::PreviousSlide => actions.push(Action::Command(Command::Previous)),
                view::Intent::NextSlide => actions.push(Action::Command(Command::Next)),
                // Opened above.
                view::Intent::OpenTopic(_) => {}
            }
        }
        // Name and text land, and a field that lost focus writes, before the centre can
        // put an announcement on air in the same frame.
        self.apply_announce_intents(painted.announcements, ui.ctx());
        self.apply_start_intents(painted.start, ui.ctx());
        self.settle_announcement_focus(ui.ctx());
        let seeking =
            self.apply_viewer_intents(painted.viewer, controls.as_ref(), &mut actions, ui.ctx());
        if !seeking {
            self.video_seek = None;
        }
        self.notice_hovered = painted.notice_hovered;
        if painted.add_outside {
            self.add_open_outside();
        }
        if painted.notice_action {
            self.apply_notice_action(ui.ctx());
        }
        if painted.notice_closed {
            self.close_notice();
        }
        if painted.progress_cancelled {
            // The row shows one of the two; an import comes first.
            if self.import_progress().is_some() {
                self.cancel_import();
            } else {
                self.cancel_backup();
            }
        }
        for intent in painted.floating {
            match intent {
                view::FloatingIntent::Backdrop => self.click_floating_backdrop(),
                other => self.floating.apply(other),
            }
        }
        self.apply_text_model_intents(painted.text_models, ui.ctx());
        if painted.page_back {
            self.leave_page();
        }
        self.apply_song_page_intents(painted.song_page, ui.ctx());
        self.apply_new_song_intents(painted.new_song, ui.ctx());
        self.apply_edit_file_intents(painted.edit_file, ui.ctx());
        self.apply_edit_deck_intents(painted.edit_deck, ui.ctx());
        if !painted.edit_fundo.is_empty() {
            self.apply_settings(ui.ctx(), painted.edit_fundo);
        }
        self.apply_compare_intents(painted.compare);
        self.library_panel.across = painted.library_across.max(1);
        self.library_panel.searching = painted.library_searching;
        self.panel_rect = painted.panel_rect;
        self.apply_library_intents(painted.library, library_data.as_ref(), ui.ctx());
        self.focus_search = false;
        self.apply_setup_intents(painted.setup, ui.ctx());
        self.sync_run_setup();
        if !self.floating.topic().is_some_and(view::Topic::is_settings) {
            self.forget_settings_undo();
        }
        self.apply_run_intents(painted.run_order, &mut actions, ui.ctx());
        self.apply_settings(ui.ctx(), painted.settings);
        self.sync_fundo_sheet();
        self.flush_sound();
        self.flush_video_volume(viewer::pointer_is_down(ui.ctx()));
        self.finish_frame(ui, actions);
        self.tell_locked_fixed();
        self.persist_ui();
    }

    /// What the centre has open now: the selection and the slide previewed in it.
    fn current_open(&self) -> Option<ui_state::OpenRef> {
        let (kind, id) = match self.selection? {
            // A file outside the run order is gone at the next start.
            Selection::Item(item) if item.is_outside_file() => return None,
            Selection::Item(item) => (ui_state::OpenKind::Item, item.0),
            Selection::Song(song) => (ui_state::OpenKind::Song, song.0),
        };
        Some(ui_state::OpenRef {
            kind,
            id,
            slide: self.preview.as_ref().and_then(|slide| slide.row),
        })
    }

    /// Writes the screen state that changed in this frame. A failed write is tried again in
    /// the next frame and shows the library notice.
    fn persist_ui(&mut self) {
        self.ui.state.open = self.current_open();
        // Frozen is saved as present or absent: a restart comes back frozen (the picture is the
        // restored live item's).
        let frozen = with_shared(&self.shared, |shared| shared.frozen);
        self.ui.state.frozen = frozen.then(ui_state::Frozen::default);
        let (topic, sheet) = self.floating.names();
        self.ui.state.draft_announcement = Some(self.announce.to_value());
        self.ui.state.floating = ui_state::FloatingOpen {
            topic: topic.map(str::to_owned),
            // The song detail window is gone: the song shows beside the list in Músicas.
            detail: false,
            sheet: sheet.map(str::to_owned),
        };
        for (key, value) in self.ui.take_changes() {
            self.writer.set_setting(key, value);
        }
    }

    /// Notices for writes the writer thread could not do. Each is sent again: the session
    /// state stays dirty, a screen-state key counts as unwritten.
    fn pump_writes(&mut self) {
        for failure in self.writer.failures() {
            let err = match failure {
                db_writer::Failure::State(err) => {
                    self.saved = None;
                    with_shared(&self.shared, |shared| shared.state_dirty = true);
                    err
                }
                db_writer::Failure::Setting(key, err) => {
                    self.ui.unwritten(key);
                    err
                }
            };
            self.notice.problem(library_notice(&self.tr, &err));
        }
    }

    /// Waits for the writer thread. Tests read the library right after a write.
    #[cfg(test)]
    fn flush_writes(&mut self) {
        self.writer.flush();
        self.pump_writes();
    }

    /// Opens again what the centre had open at the last touch. An item or song that is gone, or a
    /// slide past the end, is skipped, and the returned Fluent id names the recovery notice.
    /// A video is left closed: start-up does not put a video back on screen.
    fn restore_open(&mut self) -> Option<&'static str> {
        let open = self.ui.state.open?;
        match open.kind {
            ui_state::OpenKind::Item => {
                let id = ItemId(open.id);
                let Some(item) = self.items.iter().find(|item| item.id() == id).cloned() else {
                    return Some("recovery-open-gone");
                };
                // A video does not come back in the centre. The output stays clear too.
                if matches!(item, patmos_library::RunItem::Video(_)) {
                    return None;
                }
                self.select_item(id);
            }
            ui_state::OpenKind::Song => {
                let id = SongId(open.id);
                if !self.summaries.iter().any(|summary| summary.id == id) {
                    return Some("recovery-open-gone");
                }
                self.select_song(id);
            }
        }
        if let Some(row) = open.slide {
            self.preview_row(row);
            if self.preview.as_ref().and_then(|slide| slide.row) != Some(row) {
                return Some("recovery-slide-gone");
            }
        }
        None
    }

    fn paint_live_in(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        program: bool,
        projection_open: bool,
    ) {
        let (fade, clear) = with_shared(&self.shared, |shared| {
            let clear = shared.live.as_ref().map(Live::clear).unwrap_or_default();
            (shared.fade.clone(), clear)
        });
        self.paint_live_at(ui, rect, &fade, clear, program, projection_open);
    }

    fn output_snapshot(
        &self,
    ) -> (
        view::Kind,
        view::Motion,
        bool,
        view::AutoMark,
        Option<Duration>,
        Clear,
    ) {
        let now = Instant::now();
        let timing = self.live_timing.clone();
        with_shared(&self.shared, |shared| {
            let kind = match &shared.live {
                None => view::Kind::Nothing,
                Some(Live::Song(_)) => view::Kind::Song,
                Some(Live::Deck(deck)) => view::Kind::Deck {
                    interval: deck.interval_ms.is_some(),
                },
                Some(Live::Video { .. }) => view::Kind::Video,
                Some(Live::Background { .. }) => view::Kind::Background,
            };
            let motion = match &shared.live {
                Some(Live::Song(playback)) => view::Motion {
                    previous: playback.would_move(Command::Previous),
                    next: playback.would_move(Command::Next),
                },
                Some(Live::Deck(deck)) => view::Motion {
                    previous: deck.can_step_previous(),
                    next: deck.can_step_next(),
                },
                _ => view::Motion {
                    previous: false,
                    next: false,
                },
            };
            let running = shared.auto.is_running();
            let (mark, left) = match &shared.live {
                Some(Live::Song(playback)) if running => {
                    let left = shared.auto.remaining(now, playback, &timing);
                    let total = auto_mode::slide_duration(playback, &timing);
                    (auto_mark(auto_mode::auto_view(true, left, total)), left)
                }
                Some(Live::Deck(deck)) if running => match deck.interval() {
                    Some(total) => {
                        let left = shared.auto.remaining_fixed(now, Some(total));
                        (
                            auto_mark(auto_mode::auto_view(true, left, Some(total))),
                            left,
                        )
                    }
                    None => (view::AutoMark::Off, None),
                },
                _ => (view::AutoMark::Off, None),
            };
            let clear = shared.live.as_ref().map(Live::clear).unwrap_or_default();
            (kind, motion, running, mark, left, clear)
        })
    }

    /// The live item as text rows under Programa (05-song/05). `None` with nothing live.
    fn live_rows_state(&self) -> Option<view::LiveRowsState> {
        let title = self.live_title()?;
        let song = self.live_song.as_ref();
        // Read before the lock: it takes the same one.
        let video = self.live_video_controls().map(|controls| {
            video_now(
                &self.tr,
                controls.paused,
                controls.ready,
                controls.position_ms,
                controls.duration_ms,
                controls.end,
            )
        });
        with_shared(&self.shared, |shared| match shared.live.as_ref()? {
            Live::Song(playback) => {
                let rows = playback
                    .rows()
                    .iter()
                    .map(|row| {
                        let section = row.section.zip(song).and_then(|(at, song)| {
                            song.sections.get(at).map(|section| (at, section))
                        });
                        let heading = match section {
                            Some((at, section)) => {
                                crate::operator::section_name(&self.tr, at, section)
                            }
                            None => self.tr.t("instrumental"),
                        };
                        view::LiveRow {
                            heading,
                            lines: row
                                .text
                                .lines()
                                .filter(|line| !line.trim().is_empty())
                                .map(str::to_owned)
                                .collect(),
                        }
                    })
                    .collect();
                let live = match playback.position() {
                    Position::Row(index) => Some(index),
                    _ => None,
                };
                let next = playback.next_position();
                Some(view::LiveRowsState {
                    title,
                    rows,
                    live,
                    next: match next {
                        Some(Position::Row(index)) => Some((index, self.tr.t("song-next-tag"))),
                        _ => None,
                    },
                    end: next.is_none().then(|| match self.item_step(true) {
                        Some(_) => self
                            .tr
                            .t_args("song-end-next", &[("key", view::NEXT_ITEM_KEY.to_owned())]),
                        None => self.tr.t("song-end"),
                    }),
                    clickable: true,
                    video: None,
                })
            }
            Live::Deck(deck) => {
                let image = self.tr.t("run-item-image");
                Some(view::LiveRowsState {
                    title,
                    rows: (1..=deck.images.len())
                        .map(|n| view::LiveRow {
                            heading: format!("{image} {n}"),
                            lines: Vec::new(),
                        })
                        .collect(),
                    live: (!deck.images.is_empty()).then_some(deck.index),
                    next: deck
                        .can_step_next()
                        .then(|| (deck.index + 1, self.tr.t("song-next-tag"))),
                    end: None,
                    clickable: true,
                    video: None,
                })
            }
            Live::Video { .. } => Some(view::LiveRowsState {
                title,
                rows: Vec::new(),
                live: None,
                next: None,
                end: None,
                clickable: false,
                video,
            }),
            Live::Background { .. } => None,
        })
    }

    /// Takes the mark the moment the wall is found frozen, and drops it when it thaws.
    pub(in crate::app) fn sync_frozen_mark(&mut self) {
        if !with_shared(&self.shared, |shared| shared.frozen) {
            self.frozen_mark = None;
        } else if self.frozen_mark.is_none() {
            self.frozen_mark = Some(FrozenMark {
                item: self.live,
                title: self.live_title(),
                place: self.live_place(),
            });
        }
    }

    /// The slide of the open item that Congelar keeps on the wall.
    pub(in crate::app) fn held_row(&self) -> Option<usize> {
        let mark = self.frozen_mark.as_ref()?;
        let open = mark.item.is_some() && self.selection_item() == mark.item;
        mark.place.filter(|_| open).map(|(row, _)| row)
    }

    /// 0-based slide and how many the live item has. A video has none.
    fn live_place(&self) -> Option<(usize, usize)> {
        with_shared(&self.shared, |shared| match &shared.live {
            Some(Live::Song(playback)) => {
                let count = playback.rows().len();
                match playback.position() {
                    Position::Row(index) if count > 0 => Some((index, count)),
                    _ => None,
                }
            }
            Some(Live::Deck(deck)) if !deck.images.is_empty() => {
                Some((deck.index, deck.images.len()))
            }
            _ => None,
        })
    }

    pub(in crate::app) fn live_title(&self) -> Option<String> {
        let Some(id) = self.live else {
            if let Some(name) = with_shared(&self.shared, |shared| {
                shared
                    .on_air
                    .entries()
                    .first()
                    .map(|entry| entry.name.clone())
            }) {
                return Some(name);
            }
            return self.background_alone_title();
        };
        if let Some(song) = self.song_item(id).filter(|_| id.outside_song().is_some()) {
            let title = self.song_title(song.song);
            return Some(self.tr.t_args("live-outside", &[("title", title)]));
        }
        let item = self.row_of(id)?;
        let title = match item {
            RunItem::Song(song) => self.song_title(song.song),
            RunItem::Video(video) => self
                .media
                .iter()
                .find(|media| media.id == video.media)
                .map(|media| media.name.clone())
                .unwrap_or_else(|| self.tr.t("run-item-video")),
            RunItem::Deck(deck) => {
                if deck.name.is_empty() {
                    self.tr.t("run-item-deck")
                } else {
                    deck.name.clone()
                }
            }
            RunItem::Image(image) => self
                .media
                .iter()
                .find(|media| media.id == image.media)
                .map(|media| media.name.clone())
                .unwrap_or_else(|| self.tr.t("run-item-image")),
            RunItem::Section(section) => section.name.clone(),
            RunItem::Announcement(_) => self.tr.t("run-item-announcement"),
        };
        Some(if id.is_outside() {
            self.tr.t_args("live-outside", &[("title", title)])
        } else {
            title
        })
    }

    /// The name of a background shown with no run-order item. `None` when that is not on air.
    fn background_alone_title(&self) -> Option<String> {
        let alone = with_shared(&self.shared, |shared| {
            matches!(shared.live, Some(Live::Background { .. }))
        });
        if !alone {
            return None;
        }
        self.live_background_name()
            .or_else(|| Some(self.tr.t("monitor-program")))
    }

    /// A run-order item, or a background shown alone, is on the projector.
    pub(in crate::app) fn output_on_air(&self) -> bool {
        self.live.is_some()
            || with_shared(&self.shared, |shared| {
                matches!(shared.live, Some(Live::Background { .. }))
            })
    }

    fn toggle_flag(&mut self, flag: Flag) {
        match flag {
            Flag::Panel => {
                self.ui.state.visibility.panel = !self.ui.state.visibility.panel;
                self.programa.closed = false;
            }
            Flag::Live => {
                self.ui.state.visibility.live_monitor = !self.ui.state.visibility.live_monitor;
                self.programa.closed = false;
            }
            Flag::Graph => self.ui.state.visibility.graph = !self.ui.state.visibility.graph,
            Flag::Fundos => {
                self.ui.state.visibility.fundos = !self.ui.state.visibility.fundos;
                self.ui.fundos_chosen = true;
            }
        }
        // Written by `persist_ui` at the end of this frame.
    }

    /// Where Programa goes. A change is saved when it happens, a drag when it ends.
    fn apply_programa(&mut self, intents: Vec<view::ProgramaIntent>) {
        for intent in intents {
            // Choosing a minimized panel opens it, or nothing would seem to happen.
            if let view::ProgramaIntent::Place(place) = intent {
                let visibility = self.ui.state.visibility;
                if place == view::ProgramaPlace::Panel && !visibility.live_monitor {
                    self.toggle_flag(Flag::Live);
                } else if place == view::ProgramaPlace::Under && !visibility.panel {
                    self.toggle_flag(Flag::Panel);
                }
            }
            self.programa.apply(intent, self.ui.state.visibility);
            if matches!(intent, view::ProgramaIntent::Window(_)) {
                continue;
            }
            self.writer
                .set_setting("ui_programa", self.programa.place.key().to_owned());
            if let Some(window) = self.programa.window {
                self.writer
                    .set_setting("ui_programa_window", view::window_text(window));
            }
        }
    }

    fn toggle_preview(&mut self) {
        self.preview_mode = !self.preview_mode;
        self.ui.state.visibility.preview = self.preview_mode;
        if !self.preview_mode {
            self.preview = None;
        }
        self.persist();
    }

    fn close_notice(&mut self) {
        let Some(closed) = self.notice.as_deref().map(str::to_owned) else {
            // The black words first, then the background's error.
            if !with_shared(&self.shared, |shared| {
                std::mem::take(&mut shared.black_waiting)
            }) {
                self.background_error_hidden = true;
            }
            return;
        };
        // Only what the closed notice offered ends with it.
        if self.export_folder_notice && closed == self.tr.t("plugins-export-done") {
            self.export_folder_notice = false;
        }
        if self.undo_notice.as_ref() == Some(&closed) {
            self.undo_offer = None;
            self.undo_notice = None;
        }
        if closed == self.tr.t("notice-new-screen") {
            self.church_offer = None;
        }
        if self
            .crash
            .as_ref()
            .is_some_and(|offer| closed == crash_notice(&self.tr, offer))
        {
            self.drop_crash_offer();
        }
        self.notice.take();
    }

    /// "Voltar ao ar" only while the crash notice itself is on the bar.
    fn crash_notice_action(&self) -> Option<String> {
        let offer = self.crash.as_ref()?;
        if !self.crash_offer {
            return None;
        }
        let text = crash_notice(&self.tr, offer);
        (self.notice.as_deref() == Some(text.as_str())).then(|| self.tr.t("crash-back-action"))
    }

    fn drop_crash_offer(&mut self) {
        if !self.crash_offer && self.crash.is_none() {
            return;
        }
        if let Some(offer) = self.crash.as_ref() {
            self.notice.retract(&crash_notice(&self.tr, offer));
        }
        self.crash_offer = false;
        self.crash = None;
    }

    /// Puts back the item, slide and background the crash notice named. A video comes back paused.
    fn back_on_air(&mut self, ctx: &egui::Context) {
        let Some(offer) = self.crash.take() else {
            return;
        };
        self.crash_offer = false;
        self.notice.retract(&crash_notice(&self.tr, &offer));
        let outside = outside::saved(&lock_library(&self.library), offer.item)
            .map(|song| (song.item.song, song.item.version));
        if outside.is_none() && !self.items.iter().any(|row| row.id() == offer.item) {
            return;
        }
        match offer.live {
            crate::session::CrashLive::Video => {
                if let Some(video) = self.video_item(offer.item).cloned() {
                    self.start_video(video, true, ctx);
                }
            }
            // The usual way on air, so a lyric or deck changed since the start shows as it is now.
            crate::session::CrashLive::Slides { position, clear } => {
                let row = match position {
                    Position::Row(row) => row,
                    Position::Detour { left, .. } => left,
                };
                match outside {
                    Some((song, version)) => self.go_live_outside(song, version, row, ctx),
                    None => self.go_live(offer.item, row, ctx),
                }
                if self.live != Some(offer.item) {
                    return;
                }
                let mut commands = Vec::new();
                if let Position::Detour { section, slide, .. } = position {
                    commands.push(Command::GoToSection(section));
                    commands.extend(std::iter::repeat_n(Command::Next, slide));
                }
                if clear.black {
                    commands.push(Command::ToggleBlack);
                }
                if clear.text {
                    commands.push(Command::ToggleClearText);
                }
                if clear.background {
                    commands.push(Command::ToggleClearBackground);
                }
                for command in commands {
                    apply_command(&self.shared, command, ctx, self.output_id);
                }
                self.persist();
            }
        }
    }

    /// After a successful export, offer "Mostrar na pasta" on the notice bar.
    pub(crate) fn offer_finished_export(&mut self) {
        if self.backdrop.take_export_offer() {
            self.notice.info(self.tr.t("plugins-export-done"));
            self.export_folder_notice = true;
        }
    }

    fn reveal_exported_video(&mut self) {
        let Some(path) = self.backdrop.take_export_reveal() else {
            self.close_notice();
            return;
        };
        if let Err(err) = crate::reveal::show_in_folder(&path) {
            log::warn!("reveal the exported video: {err}");
            self.notice.problem({
                log::warn!("show in folder: {err}");
                self.tr.t("show-in-folder-failed")
            });
            self.export_folder_notice = false;
        } else {
            self.close_notice();
        }
    }

    /// Another item on the output stops Auto. A move inside the item already live does not
    /// call this. The first item, with nothing live yet, leaves a running clock alone.
    fn stop_auto_because_another_item(&self) {
        if !self.output_on_air() {
            return;
        }
        with_shared(&self.shared, |shared| {
            if shared.auto.is_running() {
                shared.auto.toggle(Instant::now());
            }
        });
    }

    fn finish_frame(&mut self, ui: &mut egui::Ui, actions: Vec<Action>) {
        let ctx = ui.ctx().clone();
        self.field_before = self.focused_field(&ctx);
        self.apply_actions(actions, &ctx);
        self.import_modal(&ctx);
        self.delete_modal(&ctx);
        self.delete_media_modal(&ctx);
        self.delete_version_modal(&ctx);
        self.take_dropped_elsewhere(ui);
        self.deck_prompt_modal(&ctx);
        self.name_prompt_modal(&ctx);
        self.close_modal(&ctx);
    }

    fn centre_open(&self) -> view::OpenItem {
        match self.selection {
            Some(Selection::Song(_)) => view::OpenItem::Song,
            Some(Selection::Item(id)) => self
                .row_of(id)
                .map(|item| match item {
                    RunItem::Song(_) => view::OpenItem::Song,
                    RunItem::Deck(_) => view::OpenItem::Deck,
                    RunItem::Video(_) => view::OpenItem::Video,
                    RunItem::Image(_) => view::OpenItem::Image,
                    RunItem::Announcement(_) => view::OpenItem::Announcement,
                    RunItem::Section(_) => view::OpenItem::Nothing,
                })
                .unwrap_or(view::OpenItem::Nothing),
            None => view::OpenItem::Nothing,
        }
    }

    fn apply_actions(&mut self, actions: Vec<Action>, ctx: &egui::Context) {
        for action in actions {
            match action {
                Action::SelectItem { id, double } => {
                    let go_video = self.recording.is_none()
                        && self.video_item(id).is_some()
                        && pointer_effect(self.preview_mode, double) == PointerEffect::Live;
                    if self.selection != Some(Selection::Item(id)) && !self.settle_slide_edit(ctx) {
                        continue;
                    }
                    self.select_item(id);
                    if go_video {
                        self.go_live(id, 0, ctx);
                    }
                }
                Action::Row { index, double } => self.activate_row(index, double, ctx),
                Action::Node { section, double } => self.activate_node(section, double, ctx),
                Action::Chip { step, double } => self.activate_chip(step, double, ctx),
                Action::Command(command) => {
                    let allowed = if command == Command::ToggleBlack {
                        with_shared(&self.shared, |shared| shared::anything_on_output(shared))
                    } else {
                        self.recording.is_none() && self.output_on_air()
                    };
                    if allowed {
                        apply_command(&self.shared, command, ctx, self.output_id);
                    }
                }
                Action::Video(command) => {
                    if self.recording.is_none()
                        && self
                            .live
                            .is_some_and(|item| self.live_videos.has_player(item))
                    {
                        live_video::push_video_command(&self.shared, command);
                        ctx.request_repaint();
                        ctx.request_repaint_of(self.output_id);
                    }
                }
                Action::SendVideoLive(id) => {
                    if self.recording.is_none()
                        && let Some(video) = self.video_item(id).cloned()
                        && self.settle_slide_edit(ctx)
                    {
                        self.go_live_video(video, ctx);
                    }
                }
                Action::SetVideoEnd { item, end } => self.set_item_video_end(item, end, ctx),
                Action::ToggleAuto => {
                    if self.recording.is_none() {
                        self.toggle_auto_at(ctx, Instant::now());
                    }
                }
                Action::RenameDeck(item) => self.rename_deck(item),
                Action::SetDeckInterval { item, interval_ms } => {
                    self.set_deck_interval(item, interval_ms, ctx);
                }
                Action::PromptDeckInterval(item) => self.prompt_deck_interval(item),
                Action::ToggleDeckLoop(item) => self.toggle_deck_loop(item, ctx),
                Action::RemoveDeckImage { item, index } => {
                    self.remove_deck_image(item, index, ctx);
                }
                Action::ReorderDeck { item, from, to } => self.reorder_deck(item, from, to, ctx),
                Action::RemoveItem(id) => self.remove_item(id, ctx),
                Action::EditArrangement => {
                    if self.recording.is_none() {
                        self.open_arrangement();
                    }
                }
                Action::BeginSlideEdit { index } => {
                    if self.recording.is_none() {
                        self.begin_slide_edit(index, ctx);
                    }
                }
                Action::SaveSlideEdit => self.save_slide_edit(ctx),
                Action::CancelSlideEdit => self.slide_edit = None,
                Action::SetBackgroundOverride(media) => self.set_background_override(media, ctx),
                Action::SetItemTemplate { item, template } => {
                    self.assign_item_template(item, template);
                }
                Action::SetSongTemplate { song, template } => {
                    self.assign_song_template(song, template);
                }
                Action::OpenRecording => {
                    if self.settle_slide_edit(ctx) {
                        self.open_recording();
                    }
                }
                Action::RecordItem(id) => {
                    if self.recording.is_none() && self.settle_slide_edit(ctx) {
                        self.select_item(id);
                        self.open_recording();
                    }
                }
            }
        }
    }
    fn load_song(
        &mut self,
        id: SongId,
        version: Option<VersionId>,
        arrangement: Option<Vec<Step>>,
    ) {
        self.refresh_song_model(Some(id));
        match lock_library(&self.library).get_song_at(id, version) {
            Ok(song) => {
                let arrangement = arrangement.unwrap_or_else(|| song.arrangement.clone());
                let same = self
                    .shown
                    .as_ref()
                    .is_some_and(|shown| shown.song == song && shown.arrangement == arrangement);
                if !same {
                    self.preview = None;
                    self.slide_edit = None;
                }
                let max_lines = self.selection_max_lines();
                let rows = patmos_core::rows(&song, &arrangement, max_lines);
                self.shown_lines = max_lines;
                self.shown = Some(Shown {
                    song,
                    arrangement,
                    rows,
                });
            }
            Err(LibraryError::NotFound) => {
                self.shown = None;
                self.preview = None;
                self.slide_edit = None;
                self.notice.problem(self.tr.t("notice-song"));
            }
            Err(err) => {
                self.shown = None;
                self.preview = None;
                self.slide_edit = None;
                self.notice.problem(library_notice(&self.tr, &err));
            }
        }
    }
    fn go_live(&mut self, item: ItemId, row: usize, ctx: &egui::Context) {
        self.drop_crash_offer();
        if let Some(video) = self.video_item(item).cloned() {
            self.go_live_video(video, ctx);
            return;
        }
        // An image goes live as a deck of one image.
        if let Some(deck) = self.deck_or_image(item) {
            self.go_live_deck(deck, row, ctx);
            return;
        }
        let is_song = self
            .items
            .iter()
            .any(|candidate| matches!(candidate.as_song(), Some(song) if song.id == item));
        if !is_song {
            return;
        }
        if self.live == Some(item) {
            apply_command(&self.shared, Command::GoTo(row), ctx, self.output_id);
            self.persist();
            return;
        }
        // The phone and the autoplay come here too: the output does not wait for a draft.
        self.settle_slide_edit(ctx);
        self.drop_reset_undo();
        self.select_item(item);
        self.put_shown_on_air(item, row, ctx);
    }

    /// The second half of going live with a song: the one just opened goes on the output.
    fn put_shown_on_air(&mut self, item: ItemId, row: usize, ctx: &egui::Context) {
        let Some(shown) = self.shown.clone() else {
            return;
        };
        let resolved = self.look_of(Some(item));
        let max_lines = resolved.template.max_lines;
        let Some(mut playback) = Playback::new(&shown.song, &shown.arrangement, max_lines) else {
            self.notice.problem(self.tr.t("notice-no-slides"));
            return;
        };
        self.stop_auto_because_another_item();
        self.commit_leave_video();
        if row > 0 {
            playback.apply(Command::GoTo(row));
        }
        self.live = Some(item);
        self.live_song = self.shown.as_ref().map(|shown| shown.song.clone());
        self.live_lines = max_lines;
        playback.set_template(resolved.key);
        playback.set_background(self.current_resolution().key);
        show_live(&self.shared, Live::Song(playback), ctx, self.output_id);
        self.persist();
    }
    /// Drops the live item. The output fades to black unless it is already black.
    fn end_live(&mut self, ctx: &egui::Context) {
        self.commit_leave_video();
        self.live = None;
        self.live_song = None;
        let output_id = self.output_id;
        with_shared(&self.shared, |shared| {
            let before = current_output(shared);
            let carry = shared::output_blacked(shared);
            shared.live = None;
            shared.idle_black = carry && shared::anything_on_output(shared);
            if before != OutputState::Black {
                retarget(shared, OutputState::Black);
            }
        });
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        ctx.request_repaint_of(output_id);
        self.persist();
    }
    /// The bar button. Back to a freshly opened show: stop a running clock, take announcements
    /// off, lift a freeze, then drop the live item. Clear flags live on the playback, so they
    /// leave with it. The roteiro, the library, the column selection and preview mode stay.
    /// "Desfazer" puts the same item, slide, clear flags and announcements back on air.
    ///
    /// Safe when the show is already clear. [`Self::end_live`] only fades when the output is
    /// not black, and the other calls do nothing when there is nothing to stop. Recording
    /// keeps the output where it is, the same as the other shortcuts.
    fn reset_presentation(&mut self, ctx: &egui::Context) {
        if self.recording.is_some() {
            return;
        }
        // With nothing on the output there is nothing to bring back: a second press keeps the
        // "Desfazer" of the first.
        let showing = with_shared(&self.shared, |shared| {
            shared.live.is_some() || !shared.on_air.entries().is_empty()
        });
        if showing {
            self.remember_reset();
        }
        self.stop_auto_for_reset();
        self.stop_announcements(ctx);
        with_shared(&self.shared, |shared| {
            // A frozen output ignores the fade `end_live` asks for, so the freeze lifts first.
            shared::set_frozen(shared, false);
        });
        self.end_live(ctx);
        if showing {
            self.offer_reset_undo();
        }
    }

    /// Stops Auto when it is running, including a clock that is up with nothing live.
    /// [`Self::stop_auto_because_another_item`] leaves that clock alone so the first item
    /// does not kill it. Reset is leaving the show, so the clock stops.
    fn stop_auto_for_reset(&self) {
        self.stop_auto_because_another_item();
        with_shared(&self.shared, |shared| {
            if shared.auto.is_running() {
                shared.auto.toggle(Instant::now());
            }
        });
    }

    /// One write of the event, live item, position, clear flags, preview mode and override.
    ///
    /// Skipped when those fields match the last write, including a frame whose command changed
    /// nothing. The write itself is the writer thread's; one that fails marks the state dirty
    /// again ([`Self::pump_writes`]) and is tried on a later frame.
    fn persist(&mut self) {
        let state = self.session_state();
        if self.saved.as_ref() != Some(&state) {
            self.writer.save_state(state.clone());
            self.saved = Some(state);
        }
        self.clear_dirty();
    }
    fn session_state(&self) -> SessionState {
        let (position, clear) = with_shared(&self.shared, |shared| match &shared.live {
            Some(live) => (live.position(), live.clear()),
            None => (Position::Row(0), Clear::default()),
        });
        SessionState {
            event: self.event.id,
            live_item: self.live.filter(|live| !live.is_outside_file()),
            position,
            clear,
            preview_mode: self.preview_mode,
            background_override: self.background_override,
        }
    }
    fn clear_dirty(&self) {
        with_shared(&self.shared, |shared| shared.state_dirty = false);
    }
    /// The list the file selection belongs to. One list at a time.
    fn choose_media(
        &mut self,
        list: &[MediaId],
        gesture: patmos_core::Gesture<MediaId>,
        scope: MediaList,
    ) {
        self.media_pick = patmos_core::pick(list, &self.media_pick, gesture);
        self.media_list = Some(scope);
    }

    /// Drops the file selection once its list is gone: the media library, that deck, or that
    /// filter of the backgrounds.
    fn release_closed_media_list(&mut self) {
        let still_open = match self.media_list {
            None => return,
            Some(MediaList::Library) => {
                library_panel::library_topic(self.floating.topic()) == Some(view::RunLibrary::Media)
            }
            Some(MediaList::Deck(id)) => self.selection_item() == Some(ItemId(id)),
            Some(MediaList::Backgrounds(filter)) => self.ui.state.bg_filter == filter,
        };
        if !still_open {
            self.media_pick = patmos_core::Pick::default();
            self.media_list = None;
        }
    }

    fn settle_selection(&mut self) {
        let next = match self.selection {
            Some(Selection::Item(id)) if id.is_outside_file() => self.selection,
            _ => kept_selection(self.selection, &self.items, &self.summaries),
        };
        if next != self.selection {
            self.selection = next;
            self.shown = None;
            self.preview = None;
        }
    }
    /// Which kind of text field has the keyboard now.
    fn focused_field(&self, ctx: &egui::Context) -> Option<TextField> {
        if !ctx.text_edit_focused() {
            return None;
        }
        if self.floating.floats() {
            return Some(TextField::Panel);
        }
        if view::fundos_search_focused(ctx) {
            return Some(TextField::Fundos);
        }
        let field = ctx
            .memory(|memory| memory.focused())
            .and_then(|id| ctx.read_response(id));
        let inside = field
            .zip(self.panel_rect)
            .is_some_and(|(field, panel)| panel.contains(field.rect.center()));
        Some(if inside {
            TextField::Panel
        } else {
            TextField::Inline
        })
    }

    /// Single-key commands and F2 to F8 are off in both windows while a dialog, a text field,
    /// a popup or a floating panel (D10: modal) has the keyboard.
    fn commands_blocked(&self, text_focused: bool, popup: bool) -> bool {
        self.modal_open()
            || text_focused
            || popup
            || self.floating.floats()
            || self.bg_preview.is_some()
    }

    /// Esc closes one layer, the one on top, and Ctrl/Cmd+Z takes back a change. Both are read
    /// before anything draws, so a field under the closed layer does not see the key too.
    ///
    /// From the top: a dialog; a menu; the checklist; the slide search; a background preview;
    /// the search in a page's lyrics; what the fundo editor has open; the sheet; the search, while it has text; the page; the
    /// choice of a song's own background; the expanded Fundos strip; several rows chosen in the run order. A text field is no layer: in
    /// a page or a sheet Esc leaves that page or sheet, as "Voltar" does. A field outside them (a
    /// section's name, a slide's text) takes the key itself.
    fn close_floating_on_escape(&mut self, ui: &mut egui::Ui) {
        if something_on_top(ui.ctx()) || self.modal_open() {
            self.leaving = false;
            return;
        }
        if std::mem::take(&mut self.leaving) {
            self.leave_top();
            return;
        }
        if !self.close_on_escape(ui) {
            self.undo_on_key(ui);
        }
    }

    /// `true` when a layer took the key.
    fn close_on_escape(&mut self, ui: &mut egui::Ui) -> bool {
        let escape = |ui: &mut egui::Ui| {
            ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        };
        let find = self.slide_find_open()
            && !self.centre_covered()
            && self.slide_edit.is_none()
            && (self.field_before.is_none() || view::slide_find_focused(ui.ctx()));
        if self.recording.is_some()
            || !ui.input(|input| input.key_pressed(egui::Key::Escape))
            || (self.field_before == Some(TextField::Inline)
                && !view::checklist_open(ui.ctx())
                && !find)
        {
            return false;
        }
        if view::checklist_open(ui.ctx()) {
            if !escape(ui) {
                return false;
            }
            view::close_checklist(ui.ctx());
            return true;
        }
        if find {
            if escape(ui) {
                self.close_slide_find();
            }
            return true;
        }
        if self.floating.sheet().is_none() && view::close_text_find(ui.ctx(), self.page) {
            let _ = escape(ui);
            return true;
        }
        // The background player sits over every panel.
        if self.bg_preview.is_some() {
            if escape(ui) {
                self.close_background_preview();
            }
            return true;
        }
        if self.close_fundo_card_on_escape(ui) {
            return true;
        }
        // In the editor Esc leaves the name field, then the screen it is on.
        if self.backdrop.editing()
            && (self.floating.sheet() == Some(view::Sheet::Fundo)
                || self.page == Some(view::Page::EditFundo)
                || self.floating.topic() == Some(view::Topic::Plugins))
            && !self.backdrop.modelos_open()
            && (self.backdrop.name_edit().is_some()
                || self.backdrop.editor_tab() != crate::backdrop::EditorTab::Start)
        {
            if escape(ui) {
                if self.backdrop.name_edit().is_some() {
                    self.backdrop.set_name_edit(None);
                } else {
                    self.backdrop
                        .set_editor_tab(crate::backdrop::EditorTab::Start);
                }
            }
            return true;
        }
        // Modelos replaces the editor body: Esc returns to the editor before the sheet closes.
        if self.backdrop.modelos_open() {
            if escape(ui) {
                self.backdrop.close_modelos();
            }
            return true;
        }
        let sheet = self.floating.floats();
        // The editor drawn in the page: its own "Voltar" goes to the list of backgrounds.
        if !sheet
            && self.floating.topic() == Some(view::Topic::Plugins)
            && self.page.is_none()
            && self.backdrop.editing()
        {
            if escape(ui) {
                self.backdrop.close_editor();
            }
            return true;
        }
        if !sheet && self.library_panel.searching && !self.search.is_empty() {
            if escape(ui) {
                self.set_library_search(String::new());
                self.focus_search = true;
            }
            return true;
        }
        if !sheet && self.field_before == Some(TextField::Fundos) && !self.bg_search.is_empty() {
            if escape(ui) {
                self.bg_search.clear();
                self.bg_colour = None;
            }
            return true;
        }
        let page = self.page.is_some() || self.floating.topic().is_some();
        if !sheet && !page && self.bg_choosing.is_some() {
            if escape(ui) {
                self.bg_choosing = None;
            }
            return true;
        }
        if !(sheet || page || self.bg_expanded) {
            // Several rows chosen in the run order go back to the open one.
            let several = !self.run_locked && self.run_pick.ids.len() > 1;
            if several && escape(ui) {
                self.run_pick = patmos_core::Pick::default();
            }
            return several;
        }
        if !escape(ui) {
            return false;
        }
        if self.field_before == Some(TextField::Panel) {
            // The field gives what was typed as it loses the keyboard, on the frame about to
            // draw, as it does for a click on "Voltar". The panel leaves on the next one.
            self.leaving = true;
            ui.ctx().request_repaint();
        } else {
            self.leave_top();
        }
        true
    }

    /// Ctrl/Cmd+F finds in the lyrics that are open: the text being written on a page, or the
    /// slides of the song in the middle. With none open it opens Músicas and focuses its search,
    /// unless a sheet is over the panels (K30). With Shift it only finds in the slides.
    fn find_on_key(&mut self, ui: &mut egui::Ui) {
        // Read first: the plain chord would take this one too.
        let slides = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        let song_open =
            !self.centre_covered() && matches!(self.centre_open(), view::OpenItem::Song);
        if ui.input_mut(|input| input.consume_key(slides, egui::Key::F)) {
            if song_open {
                self.open_slide_find();
            }
        } else if ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            let asking = self
                .new_song
                .as_ref()
                .is_some_and(|page| page.confirm_discard);
            if self.floating.sheet().is_some() {
                self.notice.info(self.tr.t("find-under-sheet"));
            } else if song_open {
                self.open_slide_find();
            } else if !asking && !view::open_text_find(ui.ctx(), self.page) {
                self.open_library_search();
            }
        }
    }

    /// Something is over the open item: a sheet, a page or the expanded Fundos strip.
    fn centre_covered(&self) -> bool {
        self.floating.floats()
            || self.page.is_some()
            || self.floating.topic().is_some()
            || self.bg_expanded
    }

    /// Leaves the sheet, else the page, else the expanded Fundos strip.
    fn leave_top(&mut self) {
        if self.floating.floats() {
            self.floating.close_top();
        } else if self.page.is_some() || self.floating.topic().is_some() {
            self.library_panel.searching = false;
            self.leave_page();
        } else {
            self.bg_expanded = false;
        }
    }

    /// The fundo editor's export card, then its colour picker, take Esc before what is under
    /// them: the sheet or page stays, with its draft. The card can outlive the sheet.
    fn close_fundo_card_on_escape(&mut self, ui: &mut egui::Ui) -> bool {
        let card = self.backdrop.export_card();
        let picker = self.backdrop.picker().is_some()
            && (self.floating.sheet() == Some(view::Sheet::Fundo)
                || self.page == Some(view::Page::EditFundo)
                || self.floating.topic() == Some(view::Topic::Plugins));
        if !(card || picker) || self.modal_open() || something_on_top(ui.ctx()) {
            return false;
        }
        if !ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            return false;
        }
        if card {
            self.backdrop.close_export_card();
        } else {
            self.backdrop.close_picker();
        }
        true
    }

    /// A request to leave the page, offered to the pages that ask before they lose a draft.
    /// Returns whether the page stays.
    fn page_guard_close(&mut self) -> bool {
        self.new_song_guard_close() || self.text_models_guard_close()
    }

    /// Opens a page over the middle column. The floating panels close so the page can be reached.
    /// A draft that would be dropped for another page asks first, and the page stays.
    pub(in crate::app) fn open_page(&mut self, page: view::Page) {
        if self.page.is_some_and(|open| open != page) && self.page_guard_close() {
            return;
        }
        self.floating.close_topic();
        self.floating.close_sheet();
        self.page = Some(page);
        self.bg_expanded = false;
    }

    /// One page holds the middle column. Opening a page closes the topic, so a page and a topic
    /// both open means the topic came later (a key, a link from another panel): it takes the
    /// column, unless the page holds a draft, which asks first and keeps the column meanwhile.
    fn settle_middle_column(&mut self) {
        if self.page.is_none() || self.floating.topic().is_none() {
            return;
        }
        if self.page_guard_close() {
            self.floating.close_topic();
        } else {
            self.close_page();
        }
    }

    /// The operator opened something for the middle column from outside it (a Roteiro row):
    /// it takes the column, with no "Voltar" first. An open topic closes (an announcement saves
    /// quietly, as on "Voltar"). A page closes too, unless it holds a draft: then it asks first
    /// and stays meanwhile, and the new content shows once it is left.
    pub(in crate::app) fn take_middle_column(&mut self) {
        if self.floating.topic() == Some(view::Topic::Announcements) {
            self.save_announcement_quietly();
        }
        self.floating.close_topic();
        if self.page.is_some() && !self.page_guard_close() {
            self.close_page();
        }
        self.bg_expanded = false;
    }

    fn toggle_shortcuts(&mut self) {
        if self.page == Some(view::Page::Shortcuts) {
            self.close_page();
        } else {
            self.open_page(view::Page::Shortcuts);
        }
    }

    /// Closes the page. Its draft goes with it at the next sync.
    pub(in crate::app) fn close_page(&mut self) {
        self.page = None;
    }

    /// "Voltar" and Esc: a song draft with changes asks first.
    fn leave_page(&mut self) {
        if self.page.is_none() {
            // A topic of the menu drawn as a page.
            if self.floating.topic() == Some(view::Topic::Announcements) {
                self.save_announcement_quietly();
            }
            self.floating.close_topic();
            return;
        }
        if !self.page_guard_close() {
            if self.page == Some(view::Page::EditDeck) {
                self.leave_edit_deck();
            } else if self.page == Some(view::Page::EditFundo) {
                self.leave_edit_fundo();
            } else if self.page == Some(view::Page::EditFile) {
                self.leave_edit_file();
            } else {
                self.close_page();
            }
        }
    }

    /// Ctrl/Cmd+Z, when no box has the key (a box undoes its own typing).
    fn undo_on_key(&mut self, ui: &mut egui::Ui) {
        if self.floating.topic() == Some(view::Topic::Event(view::EventTab::Types))
            && self.floating.sheet().is_none()
            && !ui.ctx().text_edit_focused()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Z))
        {
            self.undo_template();
            return;
        }
        if self.floating.topic().is_some_and(view::Topic::is_settings)
            && self.floating.sheet().is_none()
            && !self.settings_undo.is_empty()
            && !ui.ctx().text_edit_focused()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Z))
        {
            let ctx = ui.ctx().clone();
            self.undo_setting(&ctx);
            return;
        }
        if library_panel::library_topic(self.floating.topic())
            == Some(view::RunLibrary::Announcements)
            && self.floating.sheet().is_none()
            && !self.announce_undo.is_empty()
            && !ui.ctx().text_edit_focused()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Z))
        {
            let ctx = ui.ctx().clone();
            self.undo_announcement(&ctx);
            return;
        }
        if self.floating.floats() || ui.ctx().text_edit_focused() || self.field_before.is_some() {
            return;
        }
        let undo = |ui: &mut egui::Ui| {
            ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::Z))
        };
        match self.page {
            Some(view::Page::Song) => {
                if undo(ui) {
                    self.undo_song_page(ui.ctx());
                }
            }
            Some(view::Page::TextLook) => {
                if undo(ui) {
                    self.undo_text_look();
                }
            }
            Some(_) => {}
            None => {
                if undo(ui) {
                    self.undo_latest(ui.ctx());
                }
            }
        }
    }

    /// The Plugins page data for the fundo sheet, or for its dialogs when the strip asked to
    /// delete a look and neither the sheet nor the Plugins page is there to ask.
    pub(in crate::app) fn fundo_sheet(
        &mut self,
        ctx: &egui::Context,
        plugins_open: bool,
    ) -> Option<view::PluginsIn> {
        let sheet = self.floating.sheet() == Some(view::Sheet::Fundo);
        let asking = self.backdrop.deleting().is_some()
            || self.backdrop.other().is_some()
            || self.backdrop.export_card();
        (sheet || (asking && !plugins_open)).then(|| self.plugins_page(ctx))
    }

    /// Ask the operator window to paint again while the generated background is moving
    /// on air, on the Plugins page, on the Fundo sheet, or during an export.
    fn keep_backdrop_moving(&self, ctx: &egui::Context, fade: &patmos_core::Fade) {
        let plugins_open = self.floating.topic() == Some(view::Topic::Plugins);
        let fundo_sheet = self.floating.sheet() == Some(view::Sheet::Fundo)
            || self.page == Some(view::Page::EditFundo);
        if self.backdrop.output_moves(fade)
            || ((plugins_open || fundo_sheet) && self.backdrop.operator_moves())
            || self.look_preview_moves()
            || self.backdrop.exporting()
            || (fade.from != fade.to && fade.is_running(Instant::now()))
            || self
                .backdrop_shown
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .waiting()
        {
            ctx.request_repaint();
        }
    }

    /// A click beside a floating panel. The fundo sheet stays when the draft has changes.
    pub(in crate::app) fn click_floating_backdrop(&mut self) {
        if self.floating.sheet() == Some(view::Sheet::Fundo) && self.fundo_editor_changed() {
            return;
        }
        self.floating.apply(view::FloatingIntent::Backdrop);
    }

    /// The draft differs from the look the editor opened, or a name was typed.
    fn fundo_editor_changed(&self) -> bool {
        self.backdrop.editing() && (self.backdrop.changed() || self.backdrop.typed_name().is_some())
    }

    /// The fundo sheet follows the editor: "Voltar" closes it. Esc and "Fechar" drop unsaved
    /// changes and offer "Desfazer". A click beside the sheet does not close it while there
    /// are changes.
    pub(in crate::app) fn sync_fundo_sheet(&mut self) {
        if self.floating.sheet() == Some(view::Sheet::Fundo) {
            if !self.backdrop.editing() {
                self.floating.close_sheet();
                self.fundo_sheet = false;
            }
        } else if std::mem::take(&mut self.fundo_sheet) {
            let changed = self.fundo_editor_changed();
            let kept = changed.then(|| self.backdrop.capture_editor());
            self.backdrop.discard_editor();
            if let Some(kept) = kept {
                self.offer_fundo_undo(kept);
            }
        }
    }

    fn modal_open(&self) -> bool {
        self.import_open
            || self.pending_delete.is_some()
            || self.close_asked
            || self.pending_delete_media.is_some()
            || self.library_panel.delete_version.is_some()
            || self.deck_prompt.is_some()
            || self.name_prompt.is_some()
    }
    fn selected_song_id(&self) -> Option<SongId> {
        match self.selection? {
            Selection::Song(id) => Some(id),
            Selection::Item(item) => self.items.iter().find_map(|row| {
                row.as_song()
                    .filter(|song| song.id == item)
                    .map(|song| song.song)
            }),
        }
    }
    /// The version "Mostrar agora" opened, while `song` is the song it opened.
    fn plain_version_of(&self, song: SongId) -> Option<VersionId> {
        self.library_panel
            .plain_version
            .filter(|(plain, _)| *plain == song)
            .map(|(_, version)| version)
    }
    /// Version the selection reads. `None` is the song's first version.
    fn selected_version(&self) -> Option<VersionId> {
        let item = match self.selection? {
            Selection::Item(item) => item,
            Selection::Song(song) => return self.plain_version_of(song),
        };
        self.items
            .iter()
            .find_map(|row| row.as_song().filter(|song| song.id == item))
            .and_then(|song| song.version)
    }
    fn unsynced_of(&self, id: SongId) -> bool {
        self.summaries
            .iter()
            .find(|summary| summary.id == id)
            .is_some_and(|summary| summary.unsynced)
    }
    /// Reloads the library lists and the selection, then rebuilds playback when the live
    /// item plays `song`. An arrangement with no rows ends the live item.
    fn reload_after_library_write(&mut self, ctx: &egui::Context, song: SongId) {
        if let Err(err) = self.reload_lists() {
            self.notice.problem(library_notice(&self.tr, &err));
        }
        self.prune_song(song);
        match self.selection {
            Some(Selection::Song(id)) if id == song => {
                self.load_song(id, self.plain_version_of(id), None);
            }
            Some(Selection::Item(id)) if self.row_of(id).is_some() => {
                self.select_item(id);
            }
            _ => {}
        }
        let affects_live = self
            .live
            .and_then(|live| self.song_item(live))
            .is_some_and(|row| row.song == song);
        if affects_live {
            self.rebuild_live(ctx);
        }
    }
    fn rebuild_live(&mut self, ctx: &egui::Context) {
        let Some(live) = self.live else {
            return;
        };
        if self.video_item(live).is_some() {
            if self.row_of(live).is_none() {
                self.end_live(ctx);
            }
            return;
        }
        let Some(item) = self.song_item(live).cloned() else {
            self.end_live(ctx);
            return;
        };
        let loaded = lock_library(&self.library).get_song_at(item.song, item.version);
        let song = match loaded {
            Ok(song) => song,
            Err(err) => {
                self.notice.problem(library_notice(&self.tr, &err));
                self.end_live(ctx);
                return;
            }
        };
        self.live_song = Some(song.clone());
        let arrangement = item
            .arrangement
            .clone()
            .unwrap_or_else(|| song.arrangement.clone());
        let max_lines = self.look_of(Some(live)).template.max_lines;
        self.live_lines = max_lines;
        let output_id = self.output_id;
        let rebuilt = with_shared(&self.shared, |shared| {
            let Some(playback) = shared.live.as_mut().and_then(Live::song_mut) else {
                return false;
            };
            let before = playback.output();
            let before_pos = playback.position();
            if !playback.rebuild(&song, &arrangement, max_lines) {
                return false;
            }
            let after = playback.output();
            let moved = playback.position() != before_pos;
            if before != after {
                retarget(shared, after);
            }
            if moved {
                shared.auto.resync(Instant::now());
            }
            shared.state_dirty = true;
            true
        });
        if rebuilt {
            ctx.request_repaint_of(egui::ViewportId::ROOT);
            ctx.request_repaint_of(output_id);
        } else {
            self.end_live(ctx);
        }
    }
    fn reload_items(&mut self) -> Result<(), LibraryError> {
        self.items = lock_library(&self.library).run_order(self.event.id)?;
        self.reload_fixed();
        self.ready.mark();
        self.timing_cache.clear();
        Ok(())
    }
    fn reload_summaries(&mut self) -> Result<(), LibraryError> {
        let summaries = lock_library(&self.library).summaries()?;
        self.set_summaries(summaries);
        self.reload_song_backgrounds()?;
        self.ready.mark();
        self.timing_cache.clear();
        Ok(())
    }
    /// The song list changed: the search folds the new titles.
    fn set_summaries(&mut self, summaries: Vec<SongSummary>) {
        self.summaries = summaries;
        self.song_search.set_songs(&self.summaries);
    }
    fn reload_events(&mut self) -> Result<(), LibraryError> {
        self.setup_reads = None;
        self.events = lock_library(&self.library).events()?;
        Ok(())
    }
    fn reload_lists(&mut self) -> Result<(), LibraryError> {
        self.reload_items()?;
        self.reload_summaries()?;
        Ok(())
    }
    fn selection_is_live(&self) -> bool {
        match (self.selection, self.live) {
            (Some(Selection::Item(selected)), Some(live)) => selected == live,
            (Some(Selection::Song(song)), Some(live)) => {
                live.outside_song() == Some(song)
                    && self
                        .song_item(live)
                        .is_some_and(|item| item.version == self.plain_version_of(song))
            }
            _ => false,
        }
    }
    /// The selected run-order item, when the selection is one.
    /// The item Ctrl/Cmd + → (or ←) opens: the nearest one after (or before) the open item,
    /// or the live one with nothing open. Section headers and announcements are passed over.
    fn item_step(&self, forward: bool) -> Option<ItemId> {
        let from = self
            .selection_item()
            .or(self.live)
            .and_then(|id| self.items.iter().position(|item| item.id() == id));
        let wanted =
            |item: &&RunItem| !matches!(item, RunItem::Section(_) | RunItem::Announcement(_));
        match (from, forward) {
            (Some(at), true) => self.items.iter().skip(at + 1).find(wanted),
            (Some(at), false) => self.items.iter().take(at).rev().find(wanted),
            (None, true) => self.items.iter().find(wanted),
            (None, false) => None,
        }
        .map(RunItem::id)
    }

    /// Opens that item with its first slide chosen. Nothing changes on the wall: Enter does.
    fn open_step(&mut self, forward: bool, ctx: &egui::Context) {
        let Some(id) = self.item_step(forward) else {
            return;
        };
        if !self.settle_slide_edit(ctx) {
            return;
        }
        self.select_item(id);
        if self.selected_deck().is_some() {
            self.pick_deck_slide(0, patmos_core::Gesture::Click(0));
        }
        self.preview_row(0);
        view::reveal_run_row(ctx, id.0);
        ctx.request_repaint();
    }

    pub(in crate::app) fn selection_item(&self) -> Option<ItemId> {
        match self.selection {
            Some(Selection::Item(id)) => Some(id),
            Some(Selection::Song(_)) | None => None,
        }
    }
    /// Lines per slide for the slide list and the preview: the selection's template.
    pub(in crate::app) fn selection_max_lines(&self) -> usize {
        self.selection_template().template.max_lines
    }
    /// The look of the selection: an item's chain, or a library song's own model, then the run
    /// order's.
    pub(in crate::app) fn selection_template(&self) -> crate::templates::ResolvedTemplate {
        let song = match self.selection {
            Some(Selection::Song(_)) => self.song_model,
            _ => None,
        };
        self.templates
            .resolve_selection(self.selection_item(), song)
    }
    /// Reads the selected song's default model again.
    fn refresh_song_model(&mut self, song: Option<SongId>) {
        self.song_model = song.and_then(|song| {
            lock_library(&self.library)
                .song_template(song)
                .ok()
                .flatten()
        });
    }
    /// Reads templates again. A changed look takes the next revision, so the output crossfades.
    pub(in crate::app) fn reload_templates(&mut self) -> Result<(), LibraryError> {
        let song = self.selected_song_id();
        self.refresh_song_model(song);
        self.refresh_outside_model();
        self.templates
            .reload(&lock_library(&self.library), self.event.id, &self.items)
    }
    /// The slide list follows the selection's `max_lines`. The live playback follows the live
    /// item's, and a change rebuilds in place.
    fn sync_templates(&mut self, ctx: &egui::Context) {
        self.sync_line_counts();
        self.sync_shown_rows();
        let Some(live) = self.live else {
            return;
        };
        let resolved = self.look_of(Some(live));
        if self.video_item(live).is_some() {
            self.live_lines = resolved.template.max_lines;
            self.apply_template_key(resolved.key, ctx);
            return;
        }
        if self.live_lines != resolved.template.max_lines {
            self.rebuild_live(ctx);
            if self.live.is_none() {
                return;
            }
        }
        self.apply_template_key(resolved.key, ctx);
    }
    fn sync_shown_rows(&mut self) {
        let max_lines = self.selection_max_lines();
        if self.shown.is_none() || self.shown_lines == max_lines {
            return;
        }
        let Some(current) = self.shown.clone() else {
            return;
        };
        let Some(shown) = self.shown.as_mut() else {
            return;
        };
        shown.rows = patmos_core::rows(&current.song, &current.arrangement, max_lines);
        self.shown_lines = max_lines;
        self.preview = None;
        self.slide_edit = None;
    }
    fn apply_template_key(&mut self, key: TemplateKey, ctx: &egui::Context) {
        let output_id = self.output_id;
        let changed = with_shared(&self.shared, |shared| {
            let Some(live) = shared.live.as_mut() else {
                return false;
            };
            let before = live.output();
            live.set_template(key);
            let after = live.output();
            if before != after {
                retarget(shared, after);
                true
            } else {
                false
            }
        });
        if changed {
            ctx.request_repaint();
            ctx.request_repaint_of(output_id);
        }
    }
    fn live_anchor(&self) -> Option<usize> {
        if !self.selection_is_live() {
            return None;
        }
        with_shared(&self.shared, |shared| {
            shared
                .live
                .as_ref()
                .and_then(Live::song)
                .map(|playback| match playback.position() {
                    Position::Row(index) => index,
                    Position::Detour { left, .. } => left,
                })
        })
    }
}
/// The output window starts shown. Each toggle flips it: an even count is on the projector,
/// an odd count leaves the monitor free.
pub(in crate::app) fn projection_shown(toggles: u32) -> bool {
    toggles.is_multiple_of(2)
}

fn output_builder(
    monitor: usize,
    windowed: bool,
    windowed_size: [f32; 2],
    title: &str,
) -> egui::ViewportBuilder {
    let builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_close_button(false)
        .with_minimize_button(false);
    if windowed {
        builder.with_inner_size(windowed_size)
    } else {
        // Borderless fullscreen can still be minimized from the taskbar. No button, no taskbar
        // entry, and always on top keep the picture on the projector.
        // A window that cannot be resized gets equal minimum and maximum sizes on X11, and
        // GNOME's window manager then ignores fullscreen: the output stayed at 960x540. With
        // no border there is nothing to drag, so Linux leaves it resizable.
        builder
            .with_decorations(false)
            .with_resizable(cfg!(target_os = "linux"))
            .with_maximize_button(false)
            .with_taskbar(false)
            .with_always_on_top()
            // No inner size: egui asks for it after the window is fullscreen, and Windows then
            // shrinks the output to it. It filled a quarter of the projector.
            .with_fullscreen(true)
            .with_monitor(monitor)
    }
}

/// Commands that put a minimized window back. Empty when it is showing, so a frame does not
/// keep asking. Fullscreen output also reasserts fullscreen and always-on-top: minimizing can
/// clear both, and the picture has to return to the projector.
pub(in crate::app) fn restore_commands(
    minimized: bool,
    fullscreen: bool,
) -> Vec<egui::ViewportCommand> {
    if !minimized {
        return Vec::new();
    }
    let mut commands = vec![egui::ViewportCommand::Minimized(false)];
    if fullscreen {
        commands.push(egui::ViewportCommand::Fullscreen(true));
        commands.push(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop,
        ));
    }
    commands
}

/// F5 from the operator window.
impl PatmosApp {
    fn toggle_freeze(&mut self, ctx: &egui::Context) {
        if self.recording.is_none() {
            toggle_freeze_shared(&self.shared, ctx, self.output_id);
            self.sync_frozen_mark();
        }
    }

    /// F7, and Ver → Projeção. The live item, black and a video stay; only the window goes.
    /// Recording keeps the output where it is, the same as the other shortcuts.
    fn toggle_projection(&mut self) {
        if self.recording.is_some() {
            return;
        }
        self.projection_toggles = self.projection_toggles.wrapping_add(1);
        self.sync_awake();
    }

    /// Hold the display while F7 has the projection shown; release it when hidden.
    fn sync_awake(&mut self) {
        self.awake.sync(projection_shown(self.projection_toggles));
    }

    #[cfg(test)]
    pub(in crate::app) fn display_held(&self) -> bool {
        self.awake.held()
    }
}

/// Freezes the output, or lifts the freeze and publishes what was asked meanwhile. Both windows
/// call this, so F5 works in either.
pub(in crate::app) fn toggle_freeze_shared(
    shared: &Mutex<Shared>,
    ctx: &egui::Context,
    output_id: egui::ViewportId,
) {
    with_shared(shared, |shared| {
        // Nothing to hold: F5 is dimmed, and the key does the same as the bar.
        if !shared.frozen && !shared::anything_on_output(shared) {
            return;
        }
        let next = !shared.frozen;
        shared::set_frozen(shared, next);
    });
    ctx.request_repaint_of(egui::ViewportId::ROOT);
    ctx.request_repaint_of(output_id);
}

pub(in crate::app) fn show_live(
    shared: &Mutex<Shared>,
    mut live: Live,
    ctx: &egui::Context,
    output_id: egui::ViewportId,
) {
    let timed = matches!(live, Live::Song(_) | Live::Deck(_));
    with_shared(shared, |shared| {
        // Only F3 lifts Preto: what is put on air while black waits behind it.
        if shared::output_blacked(shared) && !live.clear().black {
            live.apply(Command::ToggleBlack);
            shared.black_waiting = true;
        }
        let before = current_output(shared);
        let after = live.output();
        shared.live = Some(live);
        shared.idle_black = false;
        if timed {
            shared.auto.resync(Instant::now());
        }
        if before != after {
            retarget(shared, after);
        }
    });
    ctx.request_repaint_of(egui::ViewportId::ROOT);
    ctx.request_repaint_of(output_id);
}

pub(in crate::app) fn lock_library(library: &Mutex<Library>) -> MutexGuard<'_, Library> {
    library
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A menu or a dialog was on screen, whoever draws it. It takes the keys.
fn something_on_top(ctx: &egui::Context) -> bool {
    egui::Popup::is_any_open(ctx)
        || ctx.any_popup_open()
        || ctx.memory(|memory| memory.top_modal_layer().is_some())
}

/// The end of a video that stops is called out for this long.
const CLOSING_MS: u64 = 10_000;

/// The live video as the column under Programa says it.
fn video_now(
    tr: &Tr,
    paused: bool,
    ready: bool,
    position_ms: u64,
    duration_ms: u64,
    end: patmos_library::VideoEnd,
) -> view::VideoNow {
    use patmos_library::VideoEnd;
    let left = duration_ms.saturating_sub(position_ms);
    view::VideoNow {
        paused,
        ready,
        played: position_ms
            .saturating_mul(1000)
            .checked_div(duration_ms)
            .map_or(0, |part| part.min(1000) as u16),
        time: if duration_ms == 0 {
            crate::media::format_duration(position_ms)
        } else {
            time_left(tr, position_ms, duration_ms)
        },
        closing: duration_ms > 0 && left <= CLOSING_MS && end != VideoEnd::Loop,
        end: tr.t(match end {
            VideoEnd::Background => "video-end-line-background",
            VideoEnd::Loop => "video-end-line-loop",
            VideoEnd::Hold => "video-end-line-hold",
        }),
        play_label: tr.t(if paused {
            "video-bar-play"
        } else {
            "video-pause"
        }),
    }
}

/// "faltam 2:47", in whole seconds, counting a started one.
fn time_left(tr: &Tr, position_ms: u64, duration_ms: u64) -> String {
    let left = duration_ms.saturating_sub(position_ms).div_ceil(1000) * 1000;
    tr.t_args(
        "video-left",
        &[("time", crate::media::format_duration(left))],
    )
}

fn library_notice(tr: &Tr, err: &LibraryError) -> String {
    crate::errors::library_error(tr, err)
}

fn crash_notice(tr: &Tr, offer: &crate::session::CrashOffer) -> String {
    let name = if offer.name.is_empty() {
        match &offer.live {
            crate::session::CrashLive::Video => tr.t("run-item-video"),
            crate::session::CrashLive::Slides { .. } if offer.slide.is_none() => {
                tr.t("run-item-image")
            }
            crate::session::CrashLive::Slides { .. } => tr.t("run-item-deck"),
        }
    } else {
        offer.name.clone()
    };
    match offer.slide {
        Some(slide) => tr.t_args(
            "crash-back",
            &[("name", name), ("slide", slide.to_string())],
        ),
        None => tr.t_args("crash-back-item", &[("name", name)]),
    }
}

/// Pixel size of the output: its screen rect in points times `pixels_per_point`.
fn output_pixel_size(screen_rect: egui::Rect, pixels_per_point: f32) -> Option<[u32; 2]> {
    if !pixels_per_point.is_finite() || pixels_per_point <= 0.0 {
        return None;
    }
    let width = (screen_rect.width() * pixels_per_point).round();
    let height = (screen_rect.height() * pixels_per_point).round();
    Some([positive_pixels(width)?, positive_pixels(height)?])
}

fn positive_pixels(value: f32) -> Option<u32> {
    if value.is_finite() && (1.0..4_294_967_296.0).contains(&value) {
        Some(value as u32)
    } else {
        None
    }
}

#[cfg(test)]
mod video_now_tests {
    use patmos_library::VideoEnd::{Background, Hold, Loop};

    use super::video_now;

    /// 15-ux/45: the time left, strong at the end, and the time played with no length.
    #[test]
    fn the_live_video_says_how_long_is_left() {
        let tr = crate::i18n::Tr::new("pt-BR");
        let playing = video_now(&tr, false, true, 83_000, 250_000, Background);
        assert_eq!(playing.time, "faltam 2:47");
        assert_eq!(playing.end, "Ao terminar: volta ao fundo");
        assert!(!playing.closing && !playing.paused);
        let paused = video_now(&tr, true, true, 240_500, 250_000, Hold);
        assert_eq!(paused.time, "faltam 0:10");
        assert!(paused.closing && paused.paused);
        assert!(!video_now(&tr, false, true, 245_000, 250_000, Loop).closing);
        let unknown = video_now(&tr, false, true, 83_000, 0, Background);
        assert_eq!((unknown.time.as_str(), unknown.played), ("1:23", 0));
        assert!(!unknown.closing);
    }
}
