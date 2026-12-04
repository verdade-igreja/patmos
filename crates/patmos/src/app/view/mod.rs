//! Regions of the redesigned operator window.
//!
//! A view takes plain data and does not name the application type. [`shell::regions`] is the
//! only geometry. Every region of the window has a view here. Where a surface has no content
//! yet (an empty centre, a floating topic without a page) it draws a labelled placeholder.

mod announcements;
mod arrangement;
mod backgrounds;
mod bg_preview;
mod centre;
mod floating;
mod library;
mod monitors;
mod placeholder;
mod recording;
mod run_order;
mod run_setup;
mod settings;
mod shell;
mod song_detail;
mod song_editor;
mod text_models;
mod top_bar;
mod transport;
mod viewer;

pub(crate) use announcements::{
    Air as AnnounceAir, Entry as AnnounceEntry, Intent as AnnounceIntent, Left as AnnounceLeft,
    State as AnnounceState, parse_secs,
};
pub(crate) use arrangement::{
    Intent as ArrangementIntent, SectionRow as ArrangementSection, State as ArrangementState,
};
pub(crate) use backgrounds::{
    Intent as BackgroundsIntent, State as BackgroundsState, Tab as BackgroundsTab,
    Tile as BackgroundTile,
};
pub(crate) use bg_preview::{Intent as PreviewIntent, State as PreviewState};
pub(crate) use centre::{
    SongCard, SongChip, SongEdit, SongGraph, SongIn, SongIntent, SongModel, SongPictures,
};
pub(crate) use floating::{EventTab, Floating, Intent as FloatingIntent, Layer, Sheet, Topic};
pub(crate) use library::{Intent as LibraryIntent, Row as LibraryRow, State as LibraryState};
pub(crate) use monitors::{FrozenNotice, Overlay as MonitorOverlay, State as MonitorState};
pub(crate) use recording::{
    Intent as RecordingIntent, Line as RecordingLine, Mode as RecordingMode,
    Phase as RecordingPhase, Slide as RecordingSlide, State as RecordingState,
};
pub(crate) use run_order::{
    AutoMenu as RunAutoMenu, AutoTransition as RunAutoTransition, Check as RunCheck,
    Confirm as RunConfirm, DeckMenu as RunDeckMenu, DropRefusal as RunDropRefusal,
    Intent as RunIntent, Kind as RunKind, Library as RunLibrary, Menu as RunMenu, Row as RunRow,
    State as RunState, Swatch as RunSwatch,
};
pub(crate) use run_setup::{
    Confirm as SetupConfirm, Direction as SetupDirection, Editor as SetupEditor,
    EditorIntent as SetupEditorIntent, Intent as SetupIntent, Mode as SetupMode, NewIn as SetupNew,
    Page as SetupPage, PreviousIn as SetupPrevious, RunEntry as SetupRun,
    TemplateEntry as SetupEntry, TemplatesIn as SetupTemplates,
};
#[cfg(test)]
pub(crate) use settings::problem_id as updates_problem_id;
pub(crate) use settings::{
    DeviceChoice, DiagIn, Intent as SettingsIntent, LinkPage, Marks, ObsIn, ObsLinks, OutputIn,
    Page as SettingsPage, PairedPhone, PhoneIn, SoundIn, Tone, UpdateProblem, UpdateState,
    UpdatesIn, phone_status,
};
pub(crate) use shell::{
    Busy, Centre, FrameIn, OpenItem, Visibility, frame, monitor_overlay, notice_line,
};
pub(crate) use song_detail::{Intent as DetailIntent, State as DetailState};
pub(crate) use song_editor::{
    Intent as EditorIntent, Mode as EditorMode, Slide as EditorSlide, SongChoice as EditorSong,
    State as EditorState,
};
pub(crate) use text_models::{
    Confirm as ModelConfirm, Edit as ModelEdit, Field as ModelField, Intent as ModelIntent,
    MediaEntry as ModelMedia, ModelEntry, State as ModelState,
};
#[cfg(target_os = "macos")]
pub(crate) use top_bar::menu_defs;
pub(crate) use top_bar::{
    AutoMark, BarState, Intent, Kind, LIGHTS_W, Motion, Tick, Wired, tick_on,
};
pub(crate) use transport::{
    Intent as VideoIntent, Selected as VideoSelected, State as VideoState, Target as VideoTarget,
    target_id,
};
pub(crate) use viewer::{
    Card as ViewerCard, Content as ViewerContent, DeckIn as ViewerDeck, Intent as ViewerIntent,
    State as ViewerState,
};

/// A dropped file for tests: only a path.
#[cfg(test)]
pub(crate) fn test_dropped_file(
    path: impl Into<std::path::PathBuf>,
) -> eframe::egui::DroppedFileHandle {
    #[derive(Debug)]
    struct Dropped(std::path::PathBuf);
    impl eframe::egui::DroppedFile for Dropped {
        fn path(&self) -> &std::path::Path {
            &self.0
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            std::fs::read(&self.0).map_err(|err| err.to_string())
        }
    }
    std::sync::Arc::new(Dropped(path.into()))
}
