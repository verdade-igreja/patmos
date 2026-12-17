//! Floating panels: a topic panel, its detail window and a sheet over them.
//!
//! [`Floating`] is the one state: which topic is open (or none), whether its detail window is
//! open, and which sheet is open (or none). The panels are modal. Each is an [`egui::Area`] at
//! its [`super::shell::Regions`] rectangle, over a dimmed backdrop that takes every click, so
//! the regions under them neither move nor answer. A [`Topic`] or [`Sheet`] with no content
//! draws a placeholder.

use eframe::egui::{self, Align2, Rect, Sense};
use patmos_core::RemoteBlock;
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics, Theme};

use super::shell::{self, Regions};
use super::{
    announcements, arrangement, library, run_setup, settings, song_detail, song_editor, text_models,
};

/// Sub-pages of the "Evento" topic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EventTab {
    New,
    Open,
    Types,
}

/// The page shown in the topic panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Topic {
    Event(EventTab),
    ChurchEvents,
    Songs,
    Slides,
    Media,
    Templates,
    Connections,
    Settings,
    /// The "Configurações" menu entries (D1). Each draws a placeholder when it has no page.
    Phone,
    Obs,
    Sound,
    Output,
    Diagnostics,
    Updates,
    Plugins,
    Emet,
}

impl Topic {
    /// Every topic. The phone-block test walks it.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 18] = [
        Self::Event(EventTab::New),
        Self::Event(EventTab::Open),
        Self::Event(EventTab::Types),
        Self::ChurchEvents,
        Self::Songs,
        Self::Slides,
        Self::Media,
        Self::Templates,
        Self::Connections,
        Self::Settings,
        Self::Phone,
        Self::Obs,
        Self::Sound,
        Self::Output,
        Self::Diagnostics,
        Self::Updates,
        Self::Plugins,
        Self::Emet,
    ];

    /// What this topic panel blocks for the phone. No wildcard arm: a new topic does not compile
    /// until it is decided. Every topic is a page that does not edit the open library item
    /// (lists, settings, the event pages), so none blocks; an editor opens as a [`Sheet`].
    pub(crate) fn remote_block(self) -> RemoteBlock {
        match self {
            Self::Event(EventTab::New | EventTab::Open | EventTab::Types)
            | Self::ChurchEvents
            | Self::Songs
            | Self::Slides
            | Self::Media
            | Self::Templates
            | Self::Connections
            | Self::Settings
            | Self::Phone
            | Self::Obs
            | Self::Sound
            | Self::Output
            | Self::Diagnostics
            | Self::Updates
            | Self::Plugins
            | Self::Emet => RemoteBlock::None,
        }
    }

    /// Which window size this topic needs. A new topic does not compile until it chooses.
    pub(crate) fn span(self) -> super::shell::Span {
        use super::shell::Span;
        match self {
            // A handful of controls, or a placeholder line.
            Self::Sound
            | Self::Output
            | Self::Diagnostics
            | Self::ChurchEvents
            | Self::Templates
            | Self::Connections
            | Self::Settings => Span::Small,
            // Notes, a pairing code and a short list need more than a dialog.
            Self::Phone | Self::Updates => Span::Medium,
            // Lists and the two-column forms use the workspace. Plugins is the recipe library.
            Self::Obs
            | Self::Plugins
            | Self::Emet
            | Self::Event(_)
            | Self::Songs
            | Self::Slides
            | Self::Media => Span::Big,
        }
    }

    fn title_id(self) -> &'static str {
        match self {
            Self::Event(EventTab::New) => "floating-event-new",
            Self::Event(EventTab::Open) => "floating-event-open",
            Self::Event(EventTab::Types) => "floating-event-types",
            Self::ChurchEvents => "floating-church-events",
            Self::Songs => "floating-songs",
            Self::Slides => "floating-slides",
            Self::Media => "floating-media",
            Self::Templates => "floating-templates",
            Self::Connections => "floating-connections",
            Self::Settings => "floating-settings",
            Self::Phone => "floating-phone",
            Self::Obs => "floating-obs",
            Self::Sound => "floating-sound",
            Self::Output => "floating-output",
            Self::Diagnostics => "floating-diagnostics",
            Self::Updates => "floating-updates",
            Self::Plugins => "floating-plugins",
            Self::Emet => "floating-emet",
        }
    }

    /// The name written under `ui_floating`.
    fn name(self) -> &'static str {
        match self {
            Self::Event(EventTab::New) => "event_new",
            Self::Event(EventTab::Open) => "event_open",
            Self::Event(EventTab::Types) => "event_types",
            Self::ChurchEvents => "church_events",
            Self::Songs => "songs",
            Self::Slides => "slides",
            Self::Media => "media",
            Self::Templates => "templates",
            Self::Connections => "connections",
            Self::Settings => "settings",
            Self::Phone => "phone",
            Self::Obs => "obs",
            Self::Sound => "sound",
            Self::Output => "output",
            Self::Diagnostics => "diagnostics",
            Self::Updates => "updates",
            Self::Plugins => "plugins",
            Self::Emet => "emet",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "event_new" => Self::Event(EventTab::New),
            "event_open" => Self::Event(EventTab::Open),
            "event_types" => Self::Event(EventTab::Types),
            "church_events" => Self::ChurchEvents,
            "songs" => Self::Songs,
            "slides" => Self::Slides,
            "media" => Self::Media,
            "templates" => Self::Templates,
            "connections" => Self::Connections,
            "settings" => Self::Settings,
            "phone" => Self::Phone,
            "obs" => Self::Obs,
            "sound" => Self::Sound,
            "output" => Self::Output,
            "diagnostics" => Self::Diagnostics,
            "updates" => Self::Updates,
            "plugins" => Self::Plugins,
            "emet" => Self::Emet,
            _ => return None,
        })
    }
}

/// What the sheet over the panels edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sheet {
    /// The song editor. It takes the wide sheet.
    Song,
    RunTemplate,
    TextModels,
    Announcements,
    /// The arrangement editor of the song open in the centre. It takes the wide sheet.
    Arrangement,
}

impl Sheet {
    /// Every sheet. The phone-block test walks it.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 5] = [
        Self::Song,
        Self::RunTemplate,
        Self::TextModels,
        Self::Announcements,
        Self::Arrangement,
    ];

    /// What this sheet blocks for the phone. No wildcard arm: a new sheet does not compile until
    /// it is decided. A sheet edits library data (a song, its arrangement, the text models, the
    /// run-order templates, the announcements), so each blocks as `Editing`.
    pub(crate) fn remote_block(self) -> RemoteBlock {
        match self {
            Self::Song
            | Self::RunTemplate
            | Self::TextModels
            | Self::Announcements
            | Self::Arrangement => RemoteBlock::Editing,
        }
    }

    fn wide(self) -> bool {
        matches!(self, Self::Song | Self::TextModels | Self::Arrangement)
    }

    /// Editors and the two-pane sheets take the workspace. A new sheet chooses here.
    fn span(self) -> super::shell::Span {
        match self {
            Self::Song
            | Self::RunTemplate
            | Self::TextModels
            | Self::Announcements
            | Self::Arrangement => super::shell::Span::Big,
        }
    }

    fn title_id(self) -> &'static str {
        match self {
            Self::Song => "floating-sheet-song",
            Self::RunTemplate => "floating-sheet-run-template",
            Self::TextModels => "floating-sheet-text-models",
            Self::Announcements => "floating-sheet-announcements",
            Self::Arrangement => "floating-sheet-arrangement",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Song => "song",
            Self::RunTemplate => "run_template",
            Self::TextModels => "text_models",
            Self::Announcements => "announcements",
            Self::Arrangement => "arrangement",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "song" => Self::Song,
            "run_template" => Self::RunTemplate,
            "text_models" => Self::TextModels,
            "announcements" => Self::Announcements,
            "arrangement" => Self::Arrangement,
            _ => return None,
        })
    }
}

/// A floating region, from the bottom of the stack to the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer {
    Topic,
    Detail,
    Sheet,
}

/// The egui order of a floating region. egui keeps layers of one order in the order they were
/// first drawn and a press only raises the one it lands on, so the topic panel (pressed to open
/// the sheet) would end up over the sheet. A higher order for the sheet keeps it on top.
fn layer_order(layer: Layer) -> egui::Order {
    match layer {
        Layer::Topic | Layer::Detail => egui::Order::Foreground,
        Layer::Sheet => egui::Order::Tooltip,
    }
}

/// What the floating panels ask for this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    /// The red button of one region closes that region.
    Close(Layer),
    /// A click on the dimmed area closes whichever region is on top.
    Backdrop,
}

/// Which floating panels are open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Floating {
    topic: Option<Topic>,
    /// Only meaningful while a topic is open.
    detail: bool,
    sheet: Option<Sheet>,
}

impl Floating {
    pub(crate) fn topic(self) -> Option<Topic> {
        self.topic
    }

    pub(crate) fn detail(self) -> bool {
        self.detail && self.topic.is_some()
    }

    pub(crate) fn sheet(self) -> Option<Sheet> {
        self.sheet
    }

    /// Any panel is open. The window is dimmed and command keys are off.
    pub(crate) fn is_open(self) -> bool {
        self.topic.is_some() || self.sheet.is_some()
    }

    /// Opens a topic. The previous topic and its detail close; a sheet stays over it.
    pub(crate) fn open_topic(&mut self, topic: Topic) {
        self.topic = Some(topic);
        self.detail = false;
    }

    /// Switches the topic and keeps the detail window as it is.
    pub(crate) fn switch_topic_keeping_detail(&mut self, topic: Topic) {
        self.topic = Some(topic);
    }

    /// Opens the detail window over the right of the topic. Without a topic there is nothing to sit over.
    pub(crate) fn open_detail(&mut self) {
        self.detail = self.topic.is_some();
    }

    /// What the open panels block for the phone: the sheet decides first, then the topic.
    pub(crate) fn remote_block(self) -> RemoteBlock {
        match (self.sheet, self.topic) {
            (Some(sheet), _) => sheet.remote_block(),
            (None, Some(topic)) => topic.remote_block(),
            (None, None) => RemoteBlock::None,
        }
    }

    pub(crate) fn open_sheet(&mut self, sheet: Sheet) {
        self.sheet = Some(sheet);
    }

    pub(crate) fn close_sheet(&mut self) {
        self.sheet = None;
    }

    pub(crate) fn close_detail(&mut self) {
        self.detail = false;
    }

    /// Closing the topic closes its detail. A sheet over it stays.
    pub(crate) fn close_topic(&mut self) {
        self.topic = None;
        self.detail = false;
    }

    /// The region on top: the sheet, then the detail window, then the topic.
    pub(crate) fn top(self) -> Option<Layer> {
        if self.sheet.is_some() {
            Some(Layer::Sheet)
        } else if self.detail() {
            Some(Layer::Detail)
        } else if self.topic.is_some() {
            Some(Layer::Topic)
        } else {
            None
        }
    }

    pub(crate) fn close(&mut self, layer: Layer) {
        match layer {
            Layer::Topic => self.close_topic(),
            Layer::Detail => self.close_detail(),
            Layer::Sheet => self.close_sheet(),
        }
    }

    /// Esc and a click on the dimmed area. Returns whether something closed.
    pub(crate) fn close_top(&mut self) -> bool {
        let Some(layer) = self.top() else {
            return false;
        };
        self.close(layer);
        true
    }

    pub(crate) fn apply(&mut self, intent: Intent) {
        match intent {
            Intent::Close(layer) => self.close(layer),
            Intent::Backdrop => {
                self.close_top();
            }
        }
    }

    pub(super) fn flags(self) -> shell::Floating {
        shell::Floating {
            topic: self.topic.is_some(),
            topic_span: self.topic.map(Topic::span).unwrap_or_default(),
            detail: self.detail(),
            sheet: self.sheet.is_some_and(|sheet| !sheet.wide()),
            sheet_wide: self.sheet.is_some_and(Sheet::wide),
            sheet_span: self.sheet.map(Sheet::span).unwrap_or_default(),
        }
    }

    /// The names saved under `ui_floating`: topic, detail and sheet.
    pub(crate) fn names(self) -> (Option<&'static str>, bool, Option<&'static str>) {
        (
            self.topic.map(Topic::name),
            self.detail(),
            self.sheet.map(Sheet::name),
        )
    }

    /// Reads the saved names back. A name this build does not know is dropped.
    pub(crate) fn from_names(topic: Option<&str>, detail: bool, sheet: Option<&str>) -> Self {
        let topic = topic.and_then(Topic::from_name);
        Self {
            topic,
            detail: detail && topic.is_some(),
            sheet: sheet.and_then(Sheet::from_name),
        }
    }
}

/// What the open panels ask for this frame.
#[derive(Default)]
pub(super) struct Shown {
    pub intents: Vec<Intent>,
    /// From the page in the topic panel (Configurações).
    pub settings: Vec<settings::Intent>,
    /// From the announcements sheet.
    pub announcements: Vec<announcements::Intent>,
    /// From the "Roteiro" page in the topic panel.
    pub setup: Vec<run_setup::Intent>,
    /// From the run-order template sheet.
    pub editor: Vec<run_setup::EditorIntent>,
    /// From the text models sheet.
    pub text_models: Vec<text_models::Intent>,
    /// From the library page (Músicas, Slides, Mídia) in the topic panel.
    pub library: Vec<library::Intent>,
    /// From the song detail window.
    pub detail: Vec<song_detail::Intent>,
    /// From the song editor sheet.
    pub song_editor: Vec<song_editor::Intent>,
    /// From the arrangement editor sheet.
    pub arrangement: Vec<arrangement::Intent>,
}

/// What the panels draw inside, when the caller has something for them.
#[derive(Clone, Copy, Default)]
pub(super) struct Content<'a, 'b> {
    /// The Configurações page of the topic panel.
    pub page: Option<&'a settings::Page>,
    /// The announcements sheet.
    pub announcements: Option<&'a announcements::State<'b>>,
    /// The "Roteiro" page of the topic panel.
    pub setup: Option<&'a run_setup::Page>,
    /// The run-order template sheet.
    pub editor: Option<&'a run_setup::Editor>,
    /// The text models sheet.
    pub text_models: Option<&'a text_models::State<'b>>,
    /// The library page of the topic panel.
    pub library: Option<&'a library::State<'b>>,
    /// The song detail window.
    pub detail: Option<&'a song_detail::State<'b>>,
    /// The song editor sheet.
    pub song_editor: Option<&'a song_editor::State<'b>>,
    /// The arrangement editor sheet.
    pub arrangement: Option<&'a arrangement::State<'b>>,
    /// A confirmation dialog is open over the panels: they must not climb over it.
    pub dialog: bool,
}

/// The body of one panel.
#[derive(Clone, Copy)]
enum Body<'a, 'b> {
    Placeholder,
    Page(&'a settings::Page),
    Announcements(&'a announcements::State<'b>),
    Setup(&'a run_setup::Page),
    Editor(&'a run_setup::Editor),
    TextModels(&'a text_models::State<'b>),
    Library(&'a library::State<'b>),
    Detail(&'a song_detail::State<'b>),
    SongEditor(&'a song_editor::State<'b>),
    Arrangement(&'a arrangement::State<'b>),
}

#[derive(Default)]
struct FromBody {
    library: Vec<library::Intent>,
    settings: Vec<settings::Intent>,
    announcements: Vec<announcements::Intent>,
    setup: Vec<run_setup::Intent>,
    editor: Vec<run_setup::EditorIntent>,
    text_models: Vec<text_models::Intent>,
    detail: Vec<song_detail::Intent>,
    song_editor: Vec<song_editor::Intent>,
    arrangement: Vec<arrangement::Intent>,
}

/// Paints the open panels over a dimmed backdrop. Later areas sit above earlier ones.
/// `content` holds what the topic panel (a Configurações page) and the sheet (announcements)
/// draw when they have something.
pub(super) fn show(
    ctx: &egui::Context,
    laid: &Regions,
    state: Floating,
    metrics: Metrics,
    tr: &Tr,
    content: Content<'_, '_>,
) -> Shown {
    let mut intents = Vec::new();
    let mut settings_intents = Vec::new();
    let mut announcement_intents = Vec::new();
    let mut setup_intents = Vec::new();
    let mut editor_intents = Vec::new();
    let mut text_model_intents = Vec::new();
    let mut library_intents = Vec::new();
    let mut detail_intents = Vec::new();
    let mut song_editor_intents = Vec::new();
    let mut arrangement_intents = Vec::new();
    if !state.is_open() {
        return Shown::default();
    }
    let mut layers = Vec::new();
    let backdrop = egui::Area::new(egui::Id::unique("floating-backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(laid.window.min)
        .constrain(false)
        .show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(laid.window.size(), Sense::click_and_drag());
            ui.painter()
                .rect_filled(rect, 0.0, ui.theme().surface.backdrop);
            response.clicked()
        });
    if backdrop.inner {
        intents.push(Intent::Backdrop);
    }
    layers.push(backdrop.response.layer_id);
    let mut panel =
        |layer: Layer, rect: Rect, title: String, fill: egui::Color32, body: Body<'_, '_>| {
            if rect.width() <= 0.0 || rect.height() <= 0.0 {
                return;
            }
            let (id, salt) = match layer {
                Layer::Topic => ("floating-topic", 0_u8),
                Layer::Detail => ("floating-detail", 1),
                Layer::Sheet => ("floating-sheet", 2),
            };
            let response = egui::Area::new(egui::Id::unique(id))
                .order(layer_order(layer))
                .fixed_pos(rect.min)
                .constrain(false)
                .show(ctx, |ui| {
                    let label = tr.t("floating-close");
                    let (response, from_body) = patmos_kit::sheet(
                        ui,
                        metrics,
                        rect,
                        ("floating-panel", salt),
                        patmos_kit::SheetSpec {
                            title: &title,
                            close_label: &label,
                            fill,
                        },
                        |child, area| paint_body(child, area, metrics, tr, body),
                    );
                    (response.intent.is_some(), from_body)
                });
            let (closed, from_body) = response.inner;
            settings_intents.extend(from_body.settings);
            announcement_intents.extend(from_body.announcements);
            setup_intents.extend(from_body.setup);
            editor_intents.extend(from_body.editor);
            text_model_intents.extend(from_body.text_models);
            library_intents.extend(from_body.library);
            detail_intents.extend(from_body.detail);
            song_editor_intents.extend(from_body.song_editor);
            arrangement_intents.extend(from_body.arrangement);
            if closed {
                intents.push(Intent::Close(layer));
            }
            layers.push(response.response.layer_id);
        };
    if let Some(topic) = state.topic() {
        panel(
            Layer::Topic,
            laid.topic,
            tr.t(topic.title_id()),
            Theme::of(ctx).surface.card,
            match (content.page, content.setup, content.library) {
                (Some(page), _, _) => Body::Page(page),
                (None, Some(page), _) => Body::Setup(page),
                (None, None, Some(library)) => Body::Library(library),
                (None, None, None) => Body::Placeholder,
            },
        );
    }
    if state.detail() {
        panel(
            Layer::Detail,
            laid.detail,
            content
                .detail
                .map_or_else(|| tr.t("floating-detail"), |detail| detail.title.to_owned()),
            Theme::of(ctx).surface.card,
            content.detail.map_or(Body::Placeholder, Body::Detail),
        );
    }
    if let Some(sheet) = state.sheet() {
        let rect = if sheet.wide() {
            laid.sheet_wide
        } else {
            laid.sheet
        };
        let title = match (sheet, content.song_editor) {
            (Sheet::Song, Some(editor)) => editor.title.to_owned(),
            _ => tr.t(sheet.title_id()),
        };
        panel(
            Layer::Sheet,
            rect,
            title,
            Theme::of(ctx).surface.control,
            match (
                sheet,
                content.announcements,
                content.editor,
                content.text_models,
            ) {
                (Sheet::Announcements, Some(state), _, _) => Body::Announcements(state),
                (Sheet::RunTemplate, _, Some(editor), _) => Body::Editor(editor),
                (Sheet::TextModels, _, _, Some(state)) => Body::TextModels(state),
                (Sheet::Song, _, _, _) => content
                    .song_editor
                    .map_or(Body::Placeholder, Body::SongEditor),
                (Sheet::Arrangement, _, _, _) => content
                    .arrangement
                    .map_or(Body::Placeholder, Body::Arrangement),
                _ => Body::Placeholder,
            },
        );
    }
    // A press raises the area it lands on. Put the stack back in order for the next frame.
    // A popup (a row's right-click menu) was opened inside a panel after the panel's own area, so
    // it is on top, and a dialog drawn after the frame is too: leave the stack alone while either
    // is open.
    if !ctx.any_popup_open() && !content.dialog {
        for layer in layers {
            ctx.move_to_top(layer);
        }
    }
    Shown {
        intents,
        settings: settings_intents,
        announcements: announcement_intents,
        setup: setup_intents,
        editor: editor_intents,
        text_models: text_model_intents,
        library: library_intents,
        detail: detail_intents,
        song_editor: song_editor_intents,
        arrangement: arrangement_intents,
    }
}

/// The body of one panel: a settings page, the announcements sheet or another sheet when there
/// is one, else a placeholder. Returns what the body asked for.
fn paint_body(
    child: &mut egui::Ui,
    area: Rect,
    metrics: Metrics,
    tr: &Tr,
    body: Body<'_, '_>,
) -> FromBody {
    match body {
        Body::Page(page) => FromBody {
            settings: settings::body(child, area, metrics, tr, page).intents,
            ..FromBody::default()
        },
        Body::Announcements(state) => FromBody {
            announcements: announcements::body(child, area, metrics, tr, state).intents,
            ..FromBody::default()
        },
        Body::Setup(page) => FromBody {
            setup: run_setup::page_body(child, area, metrics, tr, page).intents,
            ..FromBody::default()
        },
        Body::Editor(editor) => FromBody {
            editor: run_setup::editor_body(child, area, metrics, tr, editor).intents,
            ..FromBody::default()
        },
        Body::TextModels(state) => FromBody {
            text_models: text_models::body(child, area, metrics, tr, state).intents,
            ..FromBody::default()
        },
        Body::Library(state) => FromBody {
            library: library::body(child, area, metrics, tr, state).intents,
            ..FromBody::default()
        },
        Body::Detail(state) => FromBody {
            detail: song_detail::body(child, area, metrics, tr, state).intents,
            ..FromBody::default()
        },
        Body::SongEditor(state) => FromBody {
            song_editor: song_editor::body(child, area, metrics, tr, state).intents,
            ..FromBody::default()
        },
        Body::Arrangement(state) => FromBody {
            arrangement: arrangement::body(child, area, metrics, tr, state).intents,
            ..FromBody::default()
        },
        Body::Placeholder => {
            patmos_kit::paint_text(
                &*child,
                area,
                &tr.t("floating-placeholder"),
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                child.theme().text.muted,
                Align2::LEFT_TOP,
            );
            FromBody::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, Vec2};

    use super::super::window_metrics;
    use super::*;

    fn window() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 680.0))
    }

    fn shown() -> shell::Visibility {
        shell::Visibility {
            panel: true,
            live_monitor: true,
            strip: true,
            graph: false,
            fundos: true,
            preview: true,
        }
    }

    fn nothing() -> shell::Centre {
        shell::Centre {
            open: shell::OpenItem::Nothing,
            busy: shell::Busy::None,
            page: false,
        }
    }

    fn laid(state: Floating) -> Regions {
        shell::layout(
            window(),
            shown(),
            window_metrics(window().size()),
            nothing(),
            state.flags(),
        )
    }

    fn all() -> Floating {
        let mut state = Floating::default();
        state.open_topic(Topic::Songs);
        state.open_detail();
        state.open_sheet(Sheet::RunTemplate);
        state
    }

    #[test]
    fn opening_a_topic_closes_the_previous_topic_and_its_detail() {
        let mut state = Floating::default();
        state.open_topic(Topic::Songs);
        state.open_detail();
        assert!(state.detail());
        state.open_topic(Topic::Media);
        assert_eq!(state.topic(), Some(Topic::Media));
        assert!(!state.detail(), "the detail belongs to the old topic");

        state.open_detail();
        state.switch_topic_keeping_detail(Topic::Songs);
        assert!(state.detail(), "a switch that keeps the detail keeps it");

        let mut empty = Floating::default();
        empty.open_detail();
        assert!(!empty.detail(), "no topic, no detail");
    }

    #[test]
    fn the_sheet_is_drawn_over_the_topic_even_after_the_topic_was_pressed() {
        assert!(layer_order(Layer::Sheet) > layer_order(Layer::Topic));
        assert!(layer_order(Layer::Sheet) > layer_order(Layer::Detail));
        let ctx = egui::Context::default();
        let mut state = Floating::default();
        state.open_topic(Topic::Songs);
        let tr = Tr::new("pt-BR");
        let pos = Pos2::new(500.0, 200.0);
        let run = |state: Floating, events: Vec<egui::Event>| {
            let laid = laid(state);
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(window()),
                    events,
                    ..Default::default()
                },
                |_ui| {
                    show(
                        &ctx,
                        &laid,
                        state,
                        window_metrics(window().size()),
                        &tr,
                        Content::default(),
                    );
                },
            )
            .drop_without_applying_deltas();
        };
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        run(state, vec![]);
        run(state, vec![egui::Event::PointerMoved(pos)]);
        run(state, vec![button(true)]);
        run(state, vec![button(false)]);
        state.open_sheet(Sheet::RunTemplate);
        for _ in 0..3 {
            run(state, vec![]);
        }
        let top = ctx.layer_id_at(pos).expect("a layer");
        assert_eq!(
            top.order,
            egui::Order::Tooltip,
            "the sheet answers at the overlap"
        );
    }

    #[test]
    fn a_sheet_sits_over_a_topic_and_leaves_it_open() {
        let mut state = Floating::default();
        state.open_topic(Topic::Event(EventTab::Types));
        state.open_sheet(Sheet::RunTemplate);
        assert_eq!(state.topic(), Some(Topic::Event(EventTab::Types)));
        assert_eq!(state.top(), Some(Layer::Sheet));
        state.open_topic(Topic::Songs);
        assert_eq!(
            state.sheet(),
            Some(Sheet::RunTemplate),
            "a new topic keeps the sheet"
        );
        state.close_sheet();
        assert_eq!(state.topic(), Some(Topic::Songs));
        assert_eq!(state.top(), Some(Layer::Topic));
    }

    #[test]
    fn each_kind_gets_its_rectangle_in_the_layer_order() {
        let mut state = Floating::default();
        assert!(!state.is_open());
        let none = laid(state);
        for rect in [none.topic, none.detail, none.sheet, none.sheet_wide] {
            assert_eq!(rect.size(), Vec2::ZERO);
        }

        state.open_topic(Topic::Songs);
        let topic = laid(state);
        assert!(topic.topic.width() > 0.0);
        assert_eq!(topic.detail.width(), 0.0);
        assert_eq!(topic.sheet.width(), 0.0);

        state.open_detail();
        let detail = laid(state);
        assert!(detail.detail.width() > 0.0);
        assert_eq!(
            detail.topic, topic.topic,
            "opening the detail never moves the topic"
        );
        assert!(detail.topic.contains_rect(detail.detail));

        state.open_sheet(Sheet::RunTemplate);
        let sheet = laid(state);
        assert!(sheet.sheet.width() > 0.0);
        assert_eq!(sheet.sheet_wide.width(), 0.0);
        assert_eq!(sheet.topic, detail.topic);
        assert_eq!(sheet.detail, detail.detail);

        state.close_sheet();
        state.open_sheet(Sheet::Song);
        let wide = laid(state);
        assert!(wide.sheet_wide.width() > wide.sheet.width());
        assert_eq!(
            wide.sheet.width(),
            0.0,
            "the song editor uses the wide sheet"
        );

        // Closing them, top first, gives the same rectangles back in reverse.
        let mut state = all();
        assert_eq!(state.top(), Some(Layer::Sheet));
        assert!(state.close_top());
        assert_eq!(laid(state).sheet.width(), 0.0);
        assert_eq!(state.top(), Some(Layer::Detail));
        assert!(state.close_top());
        assert_eq!(laid(state).detail.width(), 0.0);
        assert!(laid(state).topic.width() > 0.0);
        assert!(state.close_top());
        assert!(!state.is_open());
        assert!(!state.close_top(), "nothing left to close");
    }

    #[test]
    fn closing_the_topic_takes_its_detail_and_leaves_a_sheet() {
        let mut state = all();
        state.close(Layer::Topic);
        assert!(!state.detail());
        assert_eq!(state.topic(), None);
        assert_eq!(state.sheet(), Some(Sheet::RunTemplate));

        let mut state = all();
        state.close(Layer::Detail);
        assert_eq!(state.topic(), Some(Topic::Songs));
        assert_eq!(state.sheet(), Some(Sheet::RunTemplate));

        let mut state = all();
        state.close(Layer::Sheet);
        assert_eq!(state.topic(), Some(Topic::Songs));
        assert!(state.detail());
    }

    #[test]
    fn the_regions_under_the_panels_do_not_move() {
        let visibility = shown();
        let centre = shell::Centre {
            open: shell::OpenItem::Song,
            busy: shell::Busy::None,
            page: false,
        };
        let metrics = window_metrics(window().size());
        let bare = shell::regions(window(), visibility, metrics, centre);
        let mut state = Floating::default();
        for step in 0..4 {
            match step {
                0 => state.open_topic(Topic::Media),
                1 => state.open_detail(),
                2 => state.open_sheet(Sheet::Song),
                _ => state.open_sheet(Sheet::Announcements),
            }
            let got = shell::layout(window(), visibility, metrics, centre, state.flags());
            for (a, b) in [
                (got.top, bare.top),
                (got.panel, bare.panel),
                (got.run_order, bare.run_order),
                (got.centre, bare.centre),
                (got.slides, bare.slides),
                (got.graph, bare.graph),
                (got.preview, bare.preview),
                (got.monitors, bare.monitors),
                (got.live_monitor, bare.live_monitor),
                (got.next_monitor, bare.next_monitor),
                (got.fundos, bare.fundos),
                (got.notice, bare.notice),
            ] {
                assert_eq!(a, b, "step {step}");
            }
        }
    }

    #[test]
    fn names_round_trip_and_an_unknown_name_is_dropped() {
        let state = all();
        let (topic, detail, sheet) = state.names();
        assert_eq!(Floating::from_names(topic, detail, sheet), state);
        for topic in [
            Topic::Event(EventTab::New),
            Topic::Event(EventTab::Open),
            Topic::Event(EventTab::Types),
            Topic::ChurchEvents,
            Topic::Songs,
            Topic::Slides,
            Topic::Media,
            Topic::Templates,
            Topic::Connections,
            Topic::Settings,
            Topic::Phone,
            Topic::Obs,
            Topic::Sound,
            Topic::Output,
            Topic::Diagnostics,
            Topic::Updates,
            Topic::Plugins,
            Topic::Emet,
        ] {
            assert_eq!(Topic::from_name(topic.name()), Some(topic));
        }
        for sheet in [
            Sheet::Song,
            Sheet::RunTemplate,
            Sheet::TextModels,
            Sheet::Announcements,
            Sheet::Arrangement,
        ] {
            assert_eq!(Sheet::from_name(sheet.name()), Some(sheet));
        }
        // The old "Checklist" page is gone (D7): a saved name for it is dropped.
        assert_eq!(Topic::from_name("event_checklist"), None);
        assert_eq!(
            Floating::from_names(Some("from_the_future"), true, Some("other")),
            Floating::default()
        );
    }

    /// The topics with no page of their own (the event and connection topics among them) draw a
    /// title and a placeholder: both must fit the topic panel at the design size and the smallest
    /// scale, in both languages. The event pages themselves are in the run setup fit test.
    #[test]
    fn every_topic_title_and_placeholder_fit_the_panel_in_both_languages() {
        use super::super::shell::{Slot, body_of};
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let (body, metrics) = body_of(size, Slot::Topic);
            let panel = body.expand2(Vec2::new(
                metrics.px(patmos_kit::space::MD),
                metrics.px(patmos_kit::space::MD) + metrics.px(patmos_kit::TITLE_H),
            ));
            let (_, close, _) = patmos_kit::sheet_parts(panel, metrics);
            let title_w = close.left() - metrics.px(patmos_kit::space::MD) - body.left();
            for language in ["pt-BR", "en"] {
                let tr = Tr::new(language);
                let width = |text: String, font: egui::FontId| {
                    ctx.fonts_mut(|fonts| {
                        fonts
                            .layout_no_wrap(text, font, egui::Color32::WHITE)
                            .size()
                            .x
                    })
                };
                for topic in Topic::ALL {
                    let title = width(
                        tr.t(topic.title_id()),
                        metrics.strong(patmos_kit::TextRole::Title),
                    );
                    assert!(
                        title <= title_w,
                        "{language} {size:?} {topic:?}: title {title} > {title_w}"
                    );
                }
                let text = width(
                    tr.t("floating-placeholder"),
                    patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                );
                assert!(text <= body.width(), "{language} {size:?}: placeholder");
            }
        }
    }

    // Headless frames: the areas register on the first pass and take clicks on the second.

    fn frame_with(ctx: &egui::Context, state: Floating, events: Vec<egui::Event>) -> Vec<Intent> {
        let tr = Tr::new("pt-BR");
        let metrics = window_metrics(window().size());
        let laid = laid(state);
        let mut out = Vec::new();
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(window()),
                events,
                ..Default::default()
            },
            |ui| {
                out = show(ui.ctx(), &laid, state, metrics, &tr, Content::default()).intents;
            },
        )
        .drop_without_applying_deltas();
        out
    }

    fn click(pos: Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        vec![egui::Event::PointerMoved(pos), button(true), button(false)]
    }

    fn click_on(state: Floating, pos: Pos2) -> Vec<Intent> {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        frame_with(&ctx, state, Vec::new());
        frame_with(&ctx, state, Vec::new());
        frame_with(&ctx, state, click(pos))
    }

    fn close_button(rect: Rect, metrics: Metrics) -> Pos2 {
        Pos2::new(
            rect.right()
                - metrics.px(patmos_kit::space::MD)
                - metrics.px(super::super::purpose::CLOSE_W) * 0.5,
            rect.top() + metrics.px(patmos_kit::TITLE_H) * 0.5,
        )
    }

    #[test]
    fn the_red_button_closes_only_its_own_region() {
        let metrics = window_metrics(window().size());
        let state = all();
        let regions = laid(state);
        // The sheet is drawn over the topic, so the topic's own button is under it. Open the
        // two that do not overlap and check each button.
        let mut side = Floating::default();
        side.open_topic(Topic::Songs);
        side.open_detail();
        let side_regions = laid(side);
        assert_eq!(
            click_on(side, close_button(side_regions.topic, metrics)),
            vec![Intent::Close(Layer::Topic)]
        );
        assert_eq!(
            click_on(side, close_button(side_regions.detail, metrics)),
            vec![Intent::Close(Layer::Detail)]
        );
        assert_eq!(
            click_on(state, close_button(regions.sheet, metrics)),
            vec![Intent::Close(Layer::Sheet)]
        );

        let mut applied = side;
        applied.apply(Intent::Close(Layer::Detail));
        assert_eq!(applied.topic(), Some(Topic::Songs));
        assert!(!applied.detail());
    }

    #[test]
    fn a_click_on_the_dimmed_area_asks_to_close_and_closes_only_the_top() {
        let state = all();
        let regions = laid(state);
        let outside = Pos2::new(regions.window.left() + 4.0, regions.window.bottom() - 4.0);
        assert_eq!(click_on(state, outside), vec![Intent::Backdrop]);

        let mut applied = state;
        applied.apply(Intent::Backdrop);
        assert_eq!(applied.sheet(), None);
        assert_eq!(applied.topic(), Some(Topic::Songs));
        assert!(applied.detail(), "only the sheet closed");
        applied.apply(Intent::Backdrop);
        assert!(!applied.detail());
        assert_eq!(applied.topic(), Some(Topic::Songs));
        applied.apply(Intent::Backdrop);
        assert!(!applied.is_open());
        applied.apply(Intent::Backdrop);
        assert!(!applied.is_open(), "nothing open, nothing to close");
    }

    #[test]
    fn a_click_inside_a_panel_does_not_reach_the_backdrop() {
        let mut state = Floating::default();
        state.open_topic(Topic::Media);
        let regions = laid(state);
        let metrics = window_metrics(window().size());
        let inside = Pos2::new(
            regions.topic.center().x,
            regions.topic.top() + metrics.px(patmos_kit::TITLE_H) * 4.0,
        );
        assert_eq!(click_on(state, inside), Vec::<Intent>::new());
    }

    #[test]
    fn nothing_is_drawn_or_asked_while_closed() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let state = Floating::default();
        assert!(frame_with(&ctx, state, click(Pos2::new(10.0, 10.0))).is_empty());
    }
}
