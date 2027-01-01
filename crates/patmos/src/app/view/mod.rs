//! Regions of the redesigned operator window.
//!
//! A view takes plain data and does not name the application type. [`shell::regions`] is the
//! only geometry. Every region of the window has a view here. Where a surface has no content
//! yet (an empty centre, a floating topic without a page) it draws a labelled placeholder.

mod announcements;
mod backgrounds;
mod bg_preview;
mod centre;
#[cfg(feature = "design")]
pub(crate) mod centre_design;
mod compare;
mod deck_fit;
mod drop_paint;
mod drop_slot;
mod edge;
mod edit_deck;
mod edit_file;
mod emet;
mod find_any;
mod find_bar;
mod floating;
mod fundo;
#[cfg(feature = "design")]
pub(crate) mod fundo_editor_design;
#[cfg(feature = "design")]
pub(crate) mod fundos_design;
mod library;
mod live_rows;
mod monitors;
#[cfg(feature = "design")]
pub(crate) mod monitors_design;
mod new_song;
mod on_air;
mod page;
mod placeholder;
mod programa;
mod purpose;
mod recording;
mod run_order;
#[cfg(feature = "design")]
pub(crate) mod run_order_design;
mod run_setup;
mod run_templates;
mod settings;
#[cfg(feature = "design")]
pub(crate) mod settings_design;
mod shell;
mod shortcuts;
mod song_detail;
mod song_page;
mod start;
mod text_find;
mod text_models;
mod top_bar;
pub(crate) use top_bar::AUTO_SHOWN;
mod transport;
mod viewer;
mod window_metrics;

pub(crate) use announcements::{Edit as AnnounceEdit, Intent as AnnounceIntent, detail_line};
pub(crate) use backgrounds::search_focused as fundos_search_focused;
#[cfg(feature = "design")]
pub(crate) use backgrounds::tile_menu_id as background_menu_id;
pub(crate) use backgrounds::{
    Filter as BackgroundsFilter, Goes as BackgroundGoes, Intent as BackgroundsIntent,
    Place as BackgroundPlace, Scope as BackgroundScope, Sort as BackgroundsSort,
    State as BackgroundsState, Tile as BackgroundTile,
};
pub(crate) use bg_preview::{Intent as PreviewIntent, State as PreviewState};
#[cfg(test)]
pub(crate) use centre::one_click_on;
pub(crate) use centre::{
    SectionKey as SongSection, SongCard, SongChip, SongEdit, SongGraph, SongIn, SongIntent,
    SongModel, SongPictures, after_live, find_focused as slide_find_focused,
};
#[cfg(feature = "design")]
pub(crate) use centre::{set_hint_open as centre_hint_open, set_item_menu as centre_item_menu};
#[cfg(feature = "design")]
pub(crate) use compare::design as compare_design;
pub(crate) use compare::{Intent as CompareIntent, Row as CompareRow, State as CompareState};
#[cfg(feature = "design")]
pub(crate) use deck_fit::{draw_card as draw_card_menu, set_menu as set_fit_menu};
pub(crate) use edit_deck::{
    Intent as EditDeckIntent, Picture as EditDeckPicture, State as EditDeckState,
};
pub(crate) use edit_file::{Intent as EditFileIntent, State as EditFileState};
pub(crate) use emet::{Connection as EmetConnection, Line as EmetLine};
pub(crate) use find_any::{Intent as FindAnyIntent, Row as FindAnyRow, State as FindAnyState};
pub(crate) use floating::{EventTab, Floating, Intent as FloatingIntent, Sheet, Topic};
pub(crate) use fundo::FAVOURITES as FAVOURITES_FILTER;
pub(crate) use fundo::{
    ColoursIn as FundoColours, EditorIn as FundoEditor, ExportCardIn as FundoExportCard,
    FeaturedIn as FundoFeatured, ModeloIn as FundoModelo, ModelosIn as FundoModelos,
    OtherIn as FundoOther, PickerIn as FundoPicker, Picture as FundoPicture, QuickIn as FundoQuick,
    StyleIn as FundoStyle, TAB_COLOURS as FUNDO_TAB_COLOURS, TAB_LAYERS as FUNDO_TAB_LAYERS,
    TAB_PALETTES as FUNDO_TAB_PALETTES, TAB_SETTINGS as FUNDO_TAB_SETTINGS,
    TAB_START as FUNDO_TAB_START, TileIn as FundoTile, hex_color as fundo_color,
    stand_of as fundo_stand,
};
pub(crate) use library::{
    Intent as LibraryIntent, Only as LibraryOnly, Row as LibraryRow, Rows as LibraryRowSource,
    State as LibraryState, TAB_COUNT as LIBRARY_TAB_COUNT,
};
#[cfg(feature = "design")]
pub(crate) use live_rows::show as live_rows_show;
pub(crate) use live_rows::{
    Intent as LiveRowsIntent, Row as LiveRow, State as LiveRowsState, VideoNow,
};
#[cfg(feature = "design")]
pub(crate) use monitors::live_slot_height;
pub(crate) use monitors::{State as MonitorState, show_projection};
#[cfg(feature = "design")]
pub(crate) use new_song::design as new_song_design;
pub(crate) use new_song::{Intent as NewSongIntent, State as NewSongState};
pub(crate) use on_air::{Act, Gesture, on_air};
pub(crate) use page::Page;
#[cfg(feature = "design")]
pub(crate) use purpose::{Purpose, PurposeExt};
pub(crate) use recording::{
    Intent as RecordingIntent, Line as RecordingLine, Mode as RecordingMode,
    Phase as RecordingPhase, Slide as RecordingSlide, State as RecordingState,
};
#[cfg(feature = "design")]
pub(crate) use run_order::ready::set_open as set_ready_open;
pub(crate) use run_order::ready::{
    Fix as ReadyFix, Intent as ReadyIntent, Problem as ReadyProblem, Ready, Tone as ReadyTone,
};
pub(crate) use run_order::{
    AutoMenu as RunAutoMenu, AutoTransition as RunAutoTransition, Check as RunCheck,
    Confirm as RunConfirm, DeckMenu as RunDeckMenu, DropRefusal as RunDropRefusal,
    FileSpot as RunFileSpot, Intent as RunIntent, Kind as RunKind, Library as RunLibrary,
    Menu as RunMenu, Row as RunRow, State as RunState, Swatch as RunSwatch,
};
#[cfg(feature = "design")]
pub(crate) use run_order::{
    NO_PICK as RUN_NO_PICK, ShownMenu as RunShownMenu, set_event_menu as run_order_event_menu,
    set_folded as run_order_fold, set_shown_menu as run_order_shown_menu, show as run_order_show,
};
pub(crate) use run_order::{checklist_open, close_checklist, reveal_run_row};
pub(crate) use run_setup::{
    Confirm as SetupConfirm, EmetCard, EmetIntent, EmetRow, Intent as SetupIntent,
    OrdersIn as SetupOrders, Page as SetupPage, RunEntry as SetupRun, Start as SetupStart,
    TemplateEntry as SetupEntry,
};
pub(crate) use run_templates::{
    Intent as TemplateIntent, Line as TemplateLine, List as TemplateList, ShownTemplate,
    TemplatesIn as SetupTemplates,
};
#[cfg(test)]
pub(crate) use settings::problem_id as updates_problem_id;
#[cfg(test)]
pub(crate) use settings::setting_was_marked;
pub(crate) use settings::{
    BackupIn, BackupNote, Control as SettingsControl, DeviceChoice, EmetIn, ExportNote,
    Intent as SettingsIntent, LANGUAGES, LanguageIn, LinkPage, Make, Marks, Nav, ObsIn, ObsLinks,
    OutputIn, OutputScreen, Page as SettingsPage, PairedPhone, PhoneIn, PluginsIn,
    Row as SettingsRow, RowMark, SoundIn, Status, Tone, UpdateProblem, UpdateState, UpdatesIn,
    mark_setting, phone_status, row_of,
};
pub(crate) use shell::{
    Busy, Centre, FrameIn, KEY_FUNDOS, OpenItem, Visibility, frame, notice_line,
};
#[cfg(feature = "design")]
pub(crate) use shell::{centre_rect, column_and_strip_rects, sheet_rect};
pub(crate) use song_detail::{Intent as DetailIntent, State as DetailState};
#[cfg(feature = "design")]
pub(crate) use song_page::design as song_page_design;
pub(crate) use song_page::{
    Intent as SongPageIntent, Row as SongPageRow, Scope as SongPageScope, Slide as SongPageSlide,
    SlideLook, State as SongPageState,
};
pub(crate) use start::{Intent as StartIntent, State as StartState};
#[cfg(feature = "design")]
pub(crate) use text_find::design as design_text_find;
pub(crate) use text_find::{close as close_text_find, open as open_text_find};
pub(crate) use text_models::{
    Confirm as ModelConfirm, Edit as ModelEdit, Field as ModelField, Group as ModelGroup,
    Intent as ModelIntent, MediaEntry as ModelMedia, ModelEntry, State as ModelState,
};
#[cfg(target_os = "macos")]
pub(crate) use top_bar::menu_defs;
pub(crate) use top_bar::{
    AutoMark, BarState, Intent, Kind, LIGHTS_W, Motion, NEXT_ITEM_KEY, Tick, Wired, tick_on,
};
pub(crate) use transport::{
    Intent as VideoIntent, Selected as VideoSelected, State as VideoState, Target as VideoTarget,
    target_id,
};
pub(crate) use viewer::{
    Card as ViewerCard, Content as ViewerContent, DeckIn as ViewerDeck, Intent as ViewerIntent,
    State as ViewerState,
};
#[cfg(feature = "design")]
pub(crate) use window_metrics::DESIGN_H;
pub(crate) use window_metrics::{DESIGN_W, SizeChoice, window_metrics};

// Sizes shared by more than one view, at scale 1. A size used by one view lives in that view.
const CHIP_H: f32 = 28.0;
const RUN_KIND_W: f32 = 16.0;
const RUN_MENU_W: f32 = 232.0;
const FONT_SLIDE: f32 = 14.0;
const SLIDE_STROKE: f32 = 2.0;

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
pub(crate) use programa::{
    Intent as ProgramaIntent, Place as ProgramaPlace, Programa, parse_window,
    show as show_programa, window_text,
};
