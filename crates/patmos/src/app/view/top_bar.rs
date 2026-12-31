//! The top bar: "Patmos", the root menus, what is on the output, and the command keys.
//!
//! Under an 1100-wide window the four roots fold into one Menu button. Each root still opens
//! the same menu, or the same panel. The keys keep a fixed width, so Auto, a live item and a
//! long title never move them. A title that does not fit the room left ellipsizes. F7 is
//! "Projeção" in the Ver menu, not a key.
//!
//! A disabled key keeps its place and returns no intent. The Auto key carries the time left,
//! or a warning bar while it waits. Menus are egui popups, so an open menu counts as a popup
//! for the command-key blocking rules and Esc closes it.

use eframe::egui::{self, Align, Align2, Color32, Id, Layout, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Button, Icon, Metrics, Size, TextRole, Theme, Variant, Width};

use super::floating::{EventTab, Floating, Topic};
use super::settings::Marks;

const MARK_GAP: f32 = 5.0;

/// Width kept free at the left of the bar for the macOS window buttons (three 12 pt buttons,
/// their gaps and a margin).
pub(crate) const LIGHTS_W: f32 = 80.0;

/// The "Patmos" word, at scale 1.
const BRAND_W: f32 = 88.0;
/// The app mark before the word, square, at scale 1.
const LOGO: f32 = 20.0;
/// The live group's slot at the bar's right, at scale 1: "NO AR", the title, "2 / 3".
/// Fixed, so the room the title ellipsizes in and the count's end never move.
pub(crate) const LIVE_W: f32 = 720.0;
/// Below this window width (design points) the menus fold into one button.
/// Four roots fit from here up; a 1280 design window keeps them. Under about 825 px the
/// window is below this width at the smallest scale and folds.
const MENUS_FOLD_W: f32 = 1100.0;
/// The dot on Configurações when a row is amber or red.
const ROOT_DOT: f32 = 6.0;

/// One caption button's width, at scale 1 (the Windows 11 proportion).
const CAPTION_W: f32 = 46.0;

/// What is on the output, for which commands can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Nothing,
    Song,
    Deck {
        interval: bool,
    },
    Video,
    /// A background on the projector with no run-order item.
    Background,
}

/// Previous and next, from the live item. A video and an empty output pass false.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Motion {
    pub previous: bool,
    pub next: bool,
}

/// Time left drawn on the Auto button. [`AutoMark::Off`] draws nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum AutoMark {
    Off,
    Waiting,
    Remaining(f32),
}

/// Which shortcut buttons are wired to a command yet. An unwired button is drawn disabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wired {
    /// "Auto".
    pub auto: bool,
    /// F5.
    pub freeze: bool,
    /// F6.
    pub announce: bool,
}

/// What the menu bar needs. The view looks up its own labels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BarState<'a> {
    pub kind: Kind,
    pub motion: Motion,
    pub auto_running: bool,
    pub auto_mark: AutoMark,
    pub recording: bool,
    /// Ctrl/Cmd + → has an item to open. Próximo shows that key when it has nowhere to go.
    pub next_item: bool,
    pub black: bool,
    pub hide_text: bool,
    pub hide_background: bool,
    pub title: Option<&'a str>,
    /// Where the live item is, when it has slides: a 0-based index and the count.
    pub place: Option<(usize, usize)>,
    pub panel: bool,
    pub live_monitor: bool,
    pub preview: bool,
    /// "Grafo" in Ver. Off leaves the centre song without a graph band.
    pub graph: bool,
    /// The church can see the output. Off: the tally says the projection is off.
    pub projection: bool,
    /// F7 has the projection hidden. A click on the off tally shows it again.
    pub projection_hidden: bool,
    /// The projector screen is gone. A click on the off tally opens Telas when F7 is still on.
    pub projector_gone: bool,
    /// A run order is chosen. "Roteiro" is soft blue while none is.
    pub run_order: bool,
    /// The output is frozen: F5 reads "Descongelar".
    pub frozen: bool,
    /// How many announcements are on air. Above zero F6 is lit, yellow, and counts them.
    pub announcements: usize,
    /// Something is on the output: a live item, an announcement, or a frozen held picture.
    pub on_output: bool,
    pub wired: Wired,
    /// Which floating panels are open, for the carets.
    pub floating: Floating,
    /// What "Configurações" marks: the phone remote and OBS.
    pub marks: Marks,
    /// The menus live in the system menu bar (macOS), so the bar draws no "Roteiro" and no roots.
    pub native_menu: bool,
    /// The bar is the window's title strip: empty space drags the window and a double click
    /// zooms it.
    pub window_drag: bool,
    /// Design pixels kept free at the left, for the window buttons the system draws there.
    pub left_inset: f32,
    /// The window has no system frame (Windows, Linux): the bar draws minimise, maximise and
    /// close at its right end.
    pub captions: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    /// Limpar tudo: back to a freshly opened show. Not a toggle, so the label never changes.
    Reset,
    Black,
    HideText,
    HideBackground,
    Auto,
    Freeze,
    StopAnnouncements,
    Panel,
    LiveMonitor,
    Preview,
    Graph,
    /// Ver → Projeção. Shows or hides the output window. Not a bar button.
    ToggleProjection,
    /// Ver → Atalhos, F1.
    Shortcuts,
    /// The search of everything, Ctrl/Cmd+K.
    Search,
    OpenTopic(Topic),
    /// "Anterior" in the bottom bar.
    PreviousSlide,
    /// "Próximo" in the bottom bar.
    NextSlide,
}

impl Intent {
    /// Opens the floating panel this intent names. Returns whether it was one.
    pub(crate) fn open_panel(self, floating: &mut Floating) -> bool {
        match self {
            Self::OpenTopic(topic) => floating.open_topic(topic),
            // The song editor is a page in the centre: the app opens it.
            _ => return false,
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AutoBar {
    pub rect: Rect,
    pub color: Color32,
}

pub(crate) struct TopOut {
    pub intents: Vec<Intent>,
    /// Read by the headless test that checks the bar sits on the button.
    pub auto_bar: Option<AutoBar>,
    /// The app mark, at the far left.
    pub logo: Rect,
    /// The "Patmos" slot, after the mark and before the menus.
    pub brand: Rect,
    /// The room between the menus and the bar's right edge. The live group sits at its right.
    pub status: Rect,
    /// The live group's slot, right-aligned in `status`; NOTHING when nothing is live.
    pub live: Rect,
    /// The menu buttons, then the shortcuts, left to right. Read by the headless tests.
    pub placed: Vec<Rect>,
    /// The entries of the menu that is open, with what each asks for. Read by the tests.
    pub entries: Vec<(Intent, Rect)>,
    /// The seven roots while the folded Menu is open, in order.
    pub fold_rows: Vec<Rect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Enables {
    pub previous: bool,
    pub next: bool,
    pub black: bool,
    pub hide_text: bool,
    pub hide_background: bool,
    pub auto: bool,
}

/// Enabled only when the command would do something. Recording turns the others off;
/// Preto stays on whenever something is on the output, an announcement alone included.
pub(crate) fn enables(
    kind: Kind,
    motion: Motion,
    auto_running: bool,
    recording: bool,
    on_output: bool,
) -> Enables {
    let black = on_output;
    if recording {
        return Enables {
            previous: false,
            next: false,
            black,
            hide_text: false,
            hide_background: false,
            auto: false,
        };
    }
    let (previous, next, hide, auto) = match kind {
        Kind::Nothing => (false, false, false, auto_running),
        Kind::Song => (motion.previous, motion.next, true, true),
        Kind::Deck { interval } => (
            motion.previous,
            motion.next,
            false,
            auto_running || interval,
        ),
        Kind::Video => (false, false, false, false),
        Kind::Background => (false, false, true, false),
    };
    Enables {
        previous,
        next,
        black,
        hide_text: hide,
        hide_background: hide,
        auto,
    }
}

/// The live pill, the title and the count. `None` when nothing is on the output.
///
/// The count is `"{n} / {count}"` when `place` is a 0-based index and a count, and `None` when
/// the live item has no slides. The pill is "NO AR" / "ON AIR" while the church can see the
/// output, and "Projeção desligada" / "Projection off" when it cannot.
pub(crate) fn on_air_parts(
    tr: &Tr,
    title: Option<&str>,
    place: Option<(usize, usize)>,
    projection: bool,
) -> Option<(String, String, Option<String>)> {
    let title = title.filter(|title| !title.is_empty())?;
    let count = match place {
        Some((index, count)) if count > 0 => Some(format!("{} / {count}", index + 1)),
        _ => None,
    };
    let pill = if projection {
        tr.t("live-monitor-tag")
    } else {
        tr.t("tally-projection-off")
    };
    Some((pill, title.to_owned(), count))
}

/// Soft blue "Roteiro" while no run order is chosen, or while one of its pages is open.
fn run_highlight(state: &BarState<'_>) -> bool {
    !state.run_order || matches!(state.floating.topic(), Some(Topic::Event(_)))
}

/// The roots that open a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Menu {
    Run,
    Library,
    Settings,
    View,
}

/// Every in-window root, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Root {
    Run,
    Library,
    Settings,
    View,
}

/// Four roots (wireframes, part 06): Músicas, Slides, Mídia and Anúncios are tabs of the
/// Biblioteca page, so they sit in its menu, not in the bar.
const ROOTS: [Root; 4] = [Root::Run, Root::Library, Root::Settings, Root::View];

impl Root {
    fn label_id(self) -> &'static str {
        match self {
            Self::Run => "menubar-run",
            Self::Library => "menubar-library",
            Self::Settings => "menubar-settings",
            Self::View => "menubar-view",
        }
    }

    fn menu(self) -> Menu {
        match self {
            Self::Run => Menu::Run,
            Self::Library => Menu::Library,
            Self::Settings => Menu::Settings,
            Self::View => Menu::View,
        }
    }

    /// Its panel is open, so it reads as chosen.
    fn panel_open(self, floating: Floating) -> bool {
        match self {
            Self::Run => matches!(floating.topic(), Some(Topic::Event(_))),
            Self::Library => {
                matches!(
                    floating.topic(),
                    Some(
                        Topic::Library
                            | Topic::Songs
                            | Topic::Slides
                            | Topic::Media
                            | Topic::Announcements
                    )
                )
            }
            Self::Settings => matches!(
                floating.topic(),
                Some(
                    Topic::Phone
                        | Topic::Obs
                        | Topic::Sound
                        | Topic::Output
                        | Topic::Language
                        | Topic::Updates
                        | Topic::Backup
                        | Topic::Plugins
                        | Topic::Emet
                )
            ),
            Self::View => false,
        }
    }
}

struct Entry {
    label_id: &'static str,
    intent: Intent,
    /// Shortcut hint drawn on the right of the row, when the menu shows one.
    key: Option<&'static str>,
}

const fn topic(label_id: &'static str, topic: Topic) -> Entry {
    Entry {
        label_id,
        intent: Intent::OpenTopic(topic),
        key: None,
    }
}

const fn command(label_id: &'static str, intent: Intent) -> Entry {
    Entry {
        label_id,
        intent,
        key: None,
    }
}

const RUN_ENTRIES: [Entry; 2] = [
    topic("menubar-run-new", Topic::Event(EventTab::New)),
    topic("menubar-run-models", Topic::Event(EventTab::Types)),
];

/// The Biblioteca menu: its four tabs, then what creates.
/// The tabs only (owner, 2026-12-18). New song and Modelos de letra live in Músicas, and
/// a new version on the song's own page.
const LIBRARY_ENTRIES: [Entry; 5] = [
    topic("lib-tab-all", Topic::Library),
    topic("menubar-songs", Topic::Songs),
    topic("menubar-slides", Topic::Slides),
    topic("menubar-media", Topic::Media),
    topic("menubar-announce", Topic::Announcements),
];

const SETTINGS_ENTRIES: [Entry; 8] = [
    topic("floating-phone", Topic::Phone),
    topic("floating-obs", Topic::Obs),
    topic("floating-sound", Topic::Sound),
    topic("floating-output", Topic::Output),
    topic("floating-language", Topic::Language),
    topic("floating-updates", Topic::Updates),
    topic("floating-backup", Topic::Backup),
    topic("floating-emet", Topic::Emet),
];

const VIEW_ENTRIES: [Entry; 6] = [
    command("view-panel", Intent::Panel),
    command("view-live", Intent::LiveMonitor),
    command("view-preview", Intent::Preview),
    command("view-graph", Intent::Graph),
    Entry {
        label_id: "view-projection",
        intent: Intent::ToggleProjection,
        key: Some("F7"),
    },
    Entry {
        label_id: "view-shortcuts",
        intent: Intent::Shortcuts,
        key: Some("F1"),
    },
];

/// The song graph is hidden (owner, 2026-12-17): it will come back later. The View menu leaves
/// "Gráfico" out while this is off; the code and its tests stay.
pub(crate) const GRAPH_SHOWN: bool = false;

/// Whether the View menu shows this entry: everything but "Gráfico" while it is hidden.
fn view_entry_shown(entry: &Entry) -> bool {
    GRAPH_SHOWN || entry.intent != Intent::Graph
}

/// What puts a tick in front of a menu entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tick {
    Panel,
    LiveMonitor,
    Preview,
    Graph,
    /// "Projeção" is ticked while the output window is shown.
    Projection,
    /// "Celular" is ticked while the phone remote is on.
    Phone,
}

impl Tick {
    pub(crate) const ALL: [Self; 6] = [
        Self::Panel,
        Self::LiveMonitor,
        Self::Preview,
        Self::Graph,
        Self::Projection,
        Self::Phone,
    ];
}

/// Whether the entry's tick is on, from the bar's state.
pub(crate) fn tick_on(tick: Tick, state: &BarState<'_>) -> bool {
    match tick {
        Tick::Panel => state.panel,
        Tick::LiveMonitor => state.live_monitor,
        Tick::Preview => state.preview,
        Tick::Graph => state.graph,
        Tick::Projection => state.projection,
        Tick::Phone => state.marks.phone.is_some(),
    }
}

/// One entry of a menu, for a menu the system draws. `label_id` is a Fluent id.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MenuItemDef {
    pub label_id: &'static str,
    pub intent: Intent,
    pub tick: Option<Tick>,
    /// Shortcut hint, such as "F7". The system menu shows it beside the label.
    pub key: Option<&'static str>,
}

/// A menu of the menu bar, in order. The in-window bar and the system menu bar both read the
/// same entries, so a menu cannot differ between systems.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MenuDef {
    pub title_id: &'static str,
    pub items: Vec<MenuItemDef>,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn defs_of(entries: &[Entry], ticks: &[Option<Tick>]) -> Vec<MenuItemDef> {
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| MenuItemDef {
            label_id: entry.label_id,
            intent: entry.intent,
            tick: ticks.get(index).copied().flatten(),
            key: entry.key,
        })
        .collect()
}

/// Every menu of the bar: "Roteiro", then the roots. A root that opens a panel (no menu in the
/// window) is a menu of one entry here, since the system bar only holds menus.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn menu_defs() -> Vec<MenuDef> {
    vec![
        MenuDef {
            title_id: "menubar-run",
            items: defs_of(&RUN_ENTRIES, &[]),
        },
        MenuDef {
            title_id: Root::Library.label_id(),
            items: defs_of(&LIBRARY_ENTRIES, &[]),
        },
        MenuDef {
            title_id: Root::Settings.label_id(),
            items: defs_of(&SETTINGS_ENTRIES, &[Some(Tick::Phone)]),
        },
        MenuDef {
            title_id: Root::View.label_id(),
            items: defs_of(
                &VIEW_ENTRIES,
                &[
                    Some(Tick::Panel),
                    Some(Tick::LiveMonitor),
                    Some(Tick::Preview),
                    Some(Tick::Graph),
                    Some(Tick::Projection),
                ],
            )
            .into_iter()
            .filter(|item| GRAPH_SHOWN || item.intent != Intent::Graph)
            .collect(),
        },
    ]
}

/// Auto is hidden (owner, 2026-12-17): no command in the bar and the A key does nothing. The
/// code and its tests stay; turn this on to bring it back.
pub(crate) const AUTO_SHOWN: bool = false;

/// How many shortcut buttons there are: F2 through F6, F8, then Auto.
const SHORTCUT_COUNT: usize = 7;
/// F2. The wider of "Esconder texto" and "Mostrar texto".
const SHORTCUT_TEXT: usize = 0;
/// F3. The wider of "Preto" and "Tirar preto".
const SHORTCUT_ALL: usize = 1;
/// F5. The wider of "Congelar" and "Descongelar".
const SHORTCUT_FREEZE: usize = 3;
/// F6. Its word counts the announcements on air.
const SHORTCUT_ANN: usize = 4;
/// F8, "Limpar tudo": set a little apart, its word in its own ink.
const SHORTCUT_RESET: usize = 5;
/// Auto, the weighted button at the end of the row.
const SHORTCUT_AUTO: usize = 6;

/// The search of everything, first in the row, before the F keys.
const SEARCH_KEY: &str = if cfg!(target_os = "macos") {
    "⌘ K"
} else {
    "Ctrl K"
};

/// The shortcuts, left to right, in the order of their F keys. F2, F3 and F5 also have a second
/// label; the strings here are the ones drawn while the flag is off.
const SHORTCUT_KEYS: [&str; SHORTCUT_COUNT] = ["F2", "F3", "F4", "F5", "F6", "F8", "A"];

fn shortcut_labels(tr: &Tr) -> [String; SHORTCUT_COUNT] {
    [
        tr.t("shortcut-hide-text"),
        tr.t("shortcut-hide-all"),
        tr.t("shortcut-clear-bg"),
        tr.t("shortcut-freeze"),
        tr.t("shortcut-stop-ann"),
        tr.t("shortcut-reset"),
        tr.t("cmd-auto"),
    ]
}

fn root_labels(tr: &Tr) -> [String; 4] {
    ROOTS.map(|root| tr.t(root.label_id()))
}

/// The window icon's mark, loaded once into the context and kept there.
fn paint_logo(ui: &egui::Ui, rect: Rect, metrics: Metrics) {
    let ctx = ui.ctx();
    let id = Id::unique("patmos-logo-texture");
    let texture = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id));
    let texture = texture.unwrap_or_else(|| {
        let icon = crate::icon::window_icon();
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [icon.width as usize, icon.height as usize],
            &icon.rgba,
        );
        let handle = ctx.load_texture("patmos-logo", image, egui::TextureOptions::LINEAR);
        ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
        handle
    });
    egui::Image::new((texture.id(), rect.size()))
        .corner_radius(metrics.radius(patmos_kit::radius::SM))
        .paint_at(ui, rect);
}

/// Spare width of a menu row, so a label never sits against its border.
const SLACK: f32 = 1.0;

pub(super) fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &BarState<'_>,
) -> TopOut {
    let mut out = TopOut {
        intents: Vec::new(),
        auto_bar: None,
        logo: Rect::ZERO,
        brand: Rect::ZERO,
        status: Rect::NOTHING,
        live: Rect::NOTHING,
        placed: Vec::new(),
        entries: Vec::new(),
        fold_rows: Vec::new(),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("top-bar")
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    let _ = child.allocate_rect(rect, egui::Sense::hover());
    let theme = ui.theme();
    child.painter().rect_filled(rect, 0, theme.surface.panel);
    child.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, theme.border.subtle),
    );
    if state.window_drag {
        // Under every button: a press on a button never reaches it.
        let ground = child.interact(
            rect,
            Id::unique(("top-bar", "window-drag")),
            egui::Sense::click_and_drag(),
        );
        patmos_kit::not_a_control(&ground);
        let ctx = child.ctx().clone();
        if ground.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if ground.double_clicked() {
            let zoomed = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!zoomed));
        }
    }

    let roots = root_labels(tr);
    let menu_label = tr.t("menubar-menu");
    let pad = metrics.space(patmos_kit::space::LG);
    let captions_w = if state.captions {
        metrics.px(CAPTION_W) * 2.0
    } else {
        0.0
    };
    let inner = Rect::from_min_max(
        Pos2::new(
            rect.left() + pad.max(metrics.px(state.left_inset)),
            rect.top(),
        ),
        Pos2::new(rect.right() - captions_w - pad, rect.bottom()),
    );
    // A window under 1100 design points folds the menus into one.
    let fold = !state.native_menu && rect.width() / metrics.scale < MENUS_FOLD_W;
    let fold_open = fold_is_open(child.ctx());
    let submenu_open = [Menu::Run, Menu::Library, Menu::Settings, Menu::View]
        .into_iter()
        .any(|menu| popup_open(&child, menu));
    let mut anchors = [None; 4];
    let mut fold_anchor = None;
    let mut settings_root = None;
    let status = {
        let mut row = bar_row(&mut child, inner, "top-menus");
        let ink = row.theme().text.primary;
        let logo_side = metrics.px(LOGO);
        let logo_gap = metrics.space(patmos_kit::space::SM);
        out.logo = Rect::from_min_size(
            Pos2::new(inner.left(), inner.center().y - logo_side * 0.5),
            Vec2::splat(logo_side),
        );
        paint_logo(&row, out.logo, metrics);
        let word_left = out.logo.right() + logo_gap;
        out.brand = Rect::from_min_size(
            Pos2::new(word_left, inner.top()),
            Vec2::new(metrics.px(BRAND_W), inner.height()),
        );
        patmos_kit::paint_text(
            &row,
            out.brand,
            "Patmos",
            metrics.strong(TextRole::Body),
            ink,
            Align2::LEFT_CENTER,
        );
        row.add_space(logo_side + logo_gap + metrics.px(BRAND_W));
        if fold {
            let response = Button::new(&menu_label)
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .width(Width::Fit)
                .icon(Icon::List)
                .on(fold_open || submenu_open || run_highlight(state))
                .show(&mut row, metrics, "top-fold");
            if response.intent.is_some() {
                set_fold_open(row.ctx(), !fold_open);
            }
            fold_anchor = Some(anchor_below(response.rect, rect));
            settings_root = Some(response.rect);
            out.placed.push(response.rect);
        } else if !state.native_menu {
            for (index, root) in ROOTS.iter().enumerate() {
                let menu = root.menu();
                let open = popup_open(&row, menu) || root.panel_open(state.floating);
                let on = if *root == Root::Run {
                    run_highlight(state) || open
                } else {
                    open
                };
                let response = Button::new(&roots[index])
                    .variant(Variant::Ghost)
                    .size(Size::Sm)
                    .width(Width::Fit)
                    .on(on)
                    .show(&mut row, metrics, ("top-root", index));
                if response.intent.is_some() {
                    egui::Popup::toggle_id(row.ctx(), menu_id(menu));
                }
                anchors[menu as usize] = Some(anchor_below(response.rect, rect));
                if *root == Root::Settings {
                    settings_root = Some(response.rect);
                }
                out.placed.push(response.rect);
            }
        }
        if let Some(color) = root_dot(&row.theme(), state.marks)
            && let Some(button) = settings_root
        {
            paint_root_dot(&row, metrics, button, color);
        }
        row.add_space(metrics.space(patmos_kit::space::XXL));
        let status_left = row.cursor().left();
        let status_right = inner.right();
        if status_left < status_right {
            Rect::from_min_max(
                Pos2::new(status_left, inner.top()),
                Pos2::new(status_right, inner.bottom()),
            )
        } else {
            Rect::NOTHING
        }
    };
    out.status = status;
    out.live = on_air(&mut child, status, metrics, tr, state, &mut out.intents);

    if state.captions {
        paint_captions(&mut child, rect, metrics, tr);
    }
    if let Some(anchor) = fold_anchor {
        show_fold(&mut child, metrics, tr, anchor, &mut out);
    }

    // Each root's menu. Folded, it opens beside the row in the Menu list.
    let align = if fold {
        egui::RectAlign::RIGHT_START
    } else {
        egui::RectAlign::BOTTOM_START
    };
    let plain = |entries: &'static [Entry]| -> Vec<(&'static Entry, Option<bool>)> {
        entries.iter().map(|entry| (entry, None)).collect()
    };
    let labels_of = |entries: &[(&Entry, Option<bool>)]| -> Vec<String> {
        entries
            .iter()
            .map(|(entry, _)| tr.t(entry.label_id))
            .collect()
    };
    if let Some(anchor) = menu_anchor(&child, Menu::Run, anchors[Menu::Run as usize], fold) {
        let run_entries = plain(&RUN_ENTRIES);
        popup_menu(
            &mut child,
            metrics,
            Menu::Run,
            anchor,
            align,
            0.0,
            &run_entries,
            &labels_of(&run_entries),
            &mut out,
        );
    }
    if let Some(anchor) = menu_anchor(&child, Menu::Library, anchors[Menu::Library as usize], fold)
    {
        let entries = plain(&LIBRARY_ENTRIES);
        popup_menu(
            &mut child,
            metrics,
            Menu::Library,
            anchor,
            align,
            0.0,
            &entries,
            &labels_of(&entries),
            &mut out,
        );
    }
    if let Some(anchor) = menu_anchor(
        &child,
        Menu::Settings,
        anchors[Menu::Settings as usize],
        fold,
    ) {
        let entries = settings_entries(state.marks);
        let labels = settings_labels(tr, state.marks);
        popup_menu(
            &mut child,
            metrics,
            Menu::Settings,
            anchor,
            align,
            0.0,
            &entries,
            &labels,
            &mut out,
        );
    }
    if let Some(anchor) = menu_anchor(&child, Menu::View, anchors[Menu::View as usize], fold) {
        let on = [
            state.panel,
            state.live_monitor,
            state.preview,
            state.graph,
            state.projection,
        ];
        let entries: Vec<_> = VIEW_ENTRIES
            .iter()
            .zip(on)
            .filter(|(entry, _)| view_entry_shown(entry))
            .map(|(entry, on)| (entry, Some(on)))
            .collect();
        popup_menu(
            &mut child,
            metrics,
            Menu::View,
            anchor,
            align,
            0.0,
            &entries,
            &labels_of(&entries),
            &mut out,
        );
    }

    out
}

/// The F-key commands of the bottom bar, from `rect`'s left edge: a key cap and a word each,
/// `space::MD` apart. Auto is drawn only while [`AUTO_SHOWN`]. Adds their intents to `out`,
/// and their rectangles to `out.placed` after the menus.
pub(super) fn show_commands(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &BarState<'_>,
    out: &mut TopOut,
) {
    commands(ui, rect, metrics, tr, state, out, AUTO_SHOWN);
}

/// [`show_commands`], with Auto drawn when `auto`. The tests turn it on to keep Auto covered.
fn commands(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &BarState<'_>,
    out: &mut TopOut,
    auto: bool,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let shortcuts = shortcut_labels(tr);
    let show_text = tr.t("shortcut-show-text");
    let show_all = tr.t("shortcut-show-all");
    let unfreeze = tr.t("shortcut-unfreeze");
    let flags = enables(
        state.kind,
        state.motion,
        state.auto_running,
        state.recording,
        state.on_output,
    );
    let specs = shortcut_specs(state, flags);
    let stop = &shortcuts[SHORTCUT_ANN];
    let counted = match state.announcements {
        0 => stop.clone(),
        count => format!("{stop} ({count})"),
    };
    // The room of the widest count, so a second announcement moves nothing.
    let widest_counted = format!("{stop} (9)");
    let shown = if auto { SHORTCUT_COUNT } else { SHORTCUT_AUTO };
    // Each command pads its cap by `space::SM` inside its click target. The row starts that
    // much early, so the first cap sits `space::LG` from the centre column's edge.
    let pad = metrics.space(patmos_kit::space::SM);
    let mut row = bar_row(
        ui,
        Rect::from_min_max(Pos2::new(rect.left() - pad, rect.top()), rect.max),
        "bottom-keys",
    );
    row.set_clip_rect(rect.expand2(Vec2::new(pad, 0.0)));
    let mut auto_button = None;
    let clear_ink = row.theme().black_text;
    let words: [(&str, &str); SHORTCUT_COUNT] = std::array::from_fn(|index| match index {
        SHORTCUT_TEXT => (
            if state.hide_text {
                show_text.as_str()
            } else {
                shortcuts[index].as_str()
            },
            wider(&row, metrics, &shortcuts[index], &show_text),
        ),
        SHORTCUT_ALL => (
            if state.black {
                show_all.as_str()
            } else {
                shortcuts[index].as_str()
            },
            wider(&row, metrics, &shortcuts[index], &show_all),
        ),
        SHORTCUT_FREEZE => (
            if state.frozen {
                unfreeze.as_str()
            } else {
                shortcuts[index].as_str()
            },
            wider(&row, metrics, &shortcuts[index], &unfreeze),
        ),
        SHORTCUT_ANN => (counted.as_str(), widest_counted.as_str()),
        _ => (shortcuts[index].as_str(), shortcuts[index].as_str()),
    });
    let search = tr.t("shortcut-search");
    // Where the row would reach Anterior, Search is its key cap alone; the tip still names it.
    let mut taken = metrics.space(patmos_kit::space::XS);
    for (index, (word, widest)) in words.iter().enumerate().take(shown) {
        let width = key_width(&row, metrics, SHORTCUT_KEYS[index], word, widest);
        taken += width + metrics.space(patmos_kit::space::XS);
        if index == SHORTCUT_RESET {
            taken += metrics.space(patmos_kit::space::XS);
        }
    }
    let full = key_width(&row, metrics, SEARCH_KEY, &search, &search);
    let previous = step_rects(rect, metrics)[0].left();
    let search_word = if rect.left() - pad + full + taken <= previous {
        search.as_str()
    } else {
        ""
    };
    // Where even that is too wide, the wider gap before the last command goes too.
    let bare = key_width(&row, metrics, SEARCH_KEY, "", "");
    let tight = search_word.is_empty() && rect.left() - pad + bare + taken > previous;
    let can_search = !state.recording;
    let response = patmos_kit::command_key(
        &mut row,
        metrics,
        "bottom-key-search",
        patmos_kit::CommandKey {
            key: SEARCH_KEY,
            word: search_word,
            widest: search_word,
            tip: &tr.t(if can_search {
                "tip-search"
            } else {
                "why-recording"
            }),
            on: false,
            enabled: can_search,
            warm: false,
            height: rect.height() / metrics.scale,
            word_ink: None,
        },
    );
    if can_search && response.intent.is_some() {
        out.intents.push(Intent::Search);
    }
    out.placed.push(response.rect);
    row.add_space(metrics.space(patmos_kit::space::XS));
    for (index, spec) in specs.iter().enumerate().take(shown) {
        let (word, widest) = words[index];
        if index == SHORTCUT_RESET && !tight {
            // With the gap after F6, `space::SM` between it and the toggles.
            row.add_space(metrics.space(patmos_kit::space::XS));
        }
        let response = patmos_kit::command_key(
            &mut row,
            metrics,
            ("bottom-key", index),
            patmos_kit::CommandKey {
                key: SHORTCUT_KEYS[index],
                word,
                widest,
                tip: &key_tip(tr, state, index, spec.enabled),
                on: spec.on,
                enabled: spec.enabled,
                warm: spec.warm,
                height: rect.height() / metrics.scale,
                word_ink: (index == SHORTCUT_RESET).then_some(clear_ink),
            },
        );
        if spec.enabled && response.intent.is_some() {
            out.intents.push(spec.intent);
        }
        if index == SHORTCUT_AUTO {
            auto_button = Some(response.rect);
        }
        out.placed.push(response.rect);
        row.add_space(metrics.space(patmos_kit::space::XS));
    }
    out.auto_bar = auto_button.and_then(|button| auto_bar(&ui.theme(), button, state.auto_mark));
    if let Some(bar) = out.auto_bar {
        row.painter().rect_filled(bar.rect, 1, bar.color);
    }
}

/// Anterior and Próximo at the right end of `rect`, the bottom bar: the largest targets with
/// Preto, always there and always in the same place (15-ux/09). Their caps are ← and →, and
/// Alt ↑ and Alt ↓ while a `page` covers the centre and its fields need the arrows. Adds their
/// intents to `out`.
pub(super) fn show_steps(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &BarState<'_>,
    page: bool,
    out: &mut TopOut,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let flags = enables(
        state.kind,
        state.motion,
        state.auto_running,
        state.recording,
        state.on_output,
    );
    let [previous, next] = step_rects(rect, metrics);
    let (previous_key, next_key) = if page {
        (PAGE_KEY_PREVIOUS, PAGE_KEY_NEXT)
    } else {
        (STEP_KEY_PREVIOUS, STEP_KEY_NEXT)
    };
    // On the last slide Próximo stops; its cap says how to go on.
    let on = state.next_item && !flags.next && !state.recording && state.kind != Kind::Nothing;
    let next_key = if on { NEXT_ITEM_KEY } else { next_key };
    for (at, label, key, enabled, intent) in [
        (
            previous,
            "step-previous",
            previous_key,
            flags.previous,
            Intent::PreviousSlide,
        ),
        (next, "step-next", next_key, flags.next, Intent::NextSlide),
    ] {
        let mut child = patmos_kit::place(ui, at, label);
        let next = intent == Intent::NextSlide;
        let tip = if next && on {
            tr.t_args("why-last-slide-next", &[("key", NEXT_ITEM_KEY.to_owned())])
        } else {
            step_tip(tr, state, next, enabled)
        };
        let pressed = patmos_kit::Button::new(&tr.t(label))
            .tip(&tip)
            .why(&tip)
            .variant(patmos_kit::Variant::Secondary)
            .width(patmos_kit::Width::Fixed(at.width() / metrics.scale))
            .key(key)
            .enabled(enabled)
            .show(&mut child, metrics, "step");
        if enabled && pressed.intent.is_some() {
            out.intents.push(intent);
        }
        out.placed.push(pressed.rect);
    }
}

/// The key that opens the next run-order item, as the bar and the live rows write it.
pub(crate) const NEXT_ITEM_KEY: &str = if cfg!(target_os = "macos") {
    "⌘ →"
} else {
    "Ctrl →"
};

/// The tip of the bottom command at `index`: what it does, or why it is dimmed.
fn key_tip(tr: &Tr, state: &BarState<'_>, index: usize, enabled: bool) -> String {
    const DOES: [&str; SHORTCUT_COUNT] = [
        "tip-hide-text",
        "tip-black",
        "tip-clear-background",
        "tip-freeze",
        "tip-stop-announcements",
        "tip-reset",
        "tip-auto",
    ];
    let id = if enabled {
        DOES[index]
    } else if state.recording {
        "why-recording"
    } else if index == SHORTCUT_ANN {
        "why-no-announcement"
    } else if !state.on_output {
        "why-nothing-on-air"
    } else {
        match state.kind {
            Kind::Video => "why-video",
            Kind::Deck { .. } => "why-images",
            _ => "why-nothing-on-air",
        }
    };
    tr.t(id)
}

/// The tip of Anterior and Próximo.
fn step_tip(tr: &Tr, state: &BarState<'_>, next: bool, enabled: bool) -> String {
    let id = if enabled {
        if next { "tip-next" } else { "tip-previous" }
    } else if state.recording {
        "why-recording"
    } else {
        match state.kind {
            Kind::Video => "why-video",
            Kind::Song | Kind::Deck { .. } if next => "why-last-slide",
            Kind::Song | Kind::Deck { .. } => "why-first-slide",
            Kind::Nothing | Kind::Background => "why-nothing-on-air",
        }
    };
    tr.t(id)
}

/// Where Anterior and Próximo sit in the bottom bar. Only the bar decides it.
pub(super) fn step_rects(rect: Rect, metrics: Metrics) -> [Rect; 2] {
    let height = metrics.px(patmos_kit::size::CONTROL);
    let top = rect.center().y - height * 0.5;
    let right = rect.right() - metrics.space(patmos_kit::space::LG);
    // A narrow window gives the commands the room the two can spare.
    let (next_w, previous_w) = if rect.width() < metrics.px(STEPS_TIGHT_W) {
        (NEXT_TIGHT_W, PREVIOUS_TIGHT_W)
    } else {
        (NEXT_W, PREVIOUS_W)
    };
    let next = Rect::from_min_size(
        Pos2::new(right - metrics.px(next_w), top),
        Vec2::new(metrics.px(next_w), height),
    );
    let left = next.left() - metrics.space(patmos_kit::space::MD) - metrics.px(previous_w);
    let previous = Rect::from_min_size(
        Pos2::new(left, top),
        Vec2::new(metrics.px(previous_w), height),
    );
    [previous, next]
}

const NEXT_W: f32 = 152.0;
const PREVIOUS_W: f32 = 132.0;
/// Under this width of the commands' row, the two take their narrow widths.
const STEPS_TIGHT_W: f32 = 1100.0;
const NEXT_TIGHT_W: f32 = 128.0;
const PREVIOUS_TIGHT_W: f32 = 126.0;
const STEP_KEY_PREVIOUS: &str = "←";
const STEP_KEY_NEXT: &str = "→";
/// Their caps while a page is open.
pub(crate) const PAGE_KEY_PREVIOUS: &str = "Alt ↑";
pub(crate) const PAGE_KEY_NEXT: &str = "Alt ↓";

/// The width a bottom command takes, from its words alone.
fn key_width(ui: &egui::Ui, metrics: Metrics, key: &str, word: &str, widest: &str) -> f32 {
    let command = patmos_kit::CommandKey {
        key,
        word,
        widest,
        on: false,
        enabled: true,
        warm: false,
        height: 0.0,
        tip: "",
        word_ink: None,
    };
    patmos_kit::command_key_width(ui, metrics, &command)
}

/// The wider of two words, so a command keeps its width when its word changes.
fn wider<'s>(ui: &egui::Ui, metrics: Metrics, a: &'s str, b: &'s str) -> &'s str {
    let font = metrics.font(TextRole::Small);
    if text_width(ui, b, font.clone()) > text_width(ui, a, font) {
        b
    } else {
        a
    }
}

fn menu_id(menu: Menu) -> Id {
    Id::unique(("menu-bar-menu", menu))
}

fn popup_open(ui: &egui::Ui, menu: Menu) -> bool {
    egui::Popup::is_id_open(ui.ctx(), menu_id(menu))
}

/// The root's rectangle, stretched down to the bottom of the bar, so a menu opens under the bar.
fn anchor_below(button: Rect, bar: Rect) -> Rect {
    Rect::from_min_max(
        button.min,
        Pos2::new(button.right(), bar.bottom().max(button.bottom())),
    )
}

fn bar_row(ui: &mut egui::Ui, rect: Rect, salt: &str) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing = Vec2::ZERO;
    child
}

fn fold_id() -> Id {
    Id::unique(("menu-bar-menu", "fold"))
}

/// The folded Menu keeps its own open flag: egui remembers one open popup per viewport, and
/// that one belongs to the submenu opened from a row, so the roots stay up beside it.
fn fold_is_open(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp(fold_id()).unwrap_or(false))
}

fn set_fold_open(ctx: &egui::Context, open: bool) {
    ctx.data_mut(|data| data.insert_temp(fold_id(), open));
}

fn anchor_memory_id(menu: Menu) -> Id {
    Id::unique(("menu-bar-anchor", menu))
}

fn remember_anchor(ctx: &egui::Context, menu: Menu, rect: Rect) {
    ctx.data_mut(|data| data.insert_temp(anchor_memory_id(menu), rect));
}

fn remembered_anchor(ui: &egui::Ui, menu: Menu) -> Option<Rect> {
    ui.ctx().data(|data| data.get_temp(anchor_memory_id(menu)))
}

/// A fresh anchor from a root button, or the row remembered while the Menu list is closed.
fn menu_anchor(ui: &egui::Ui, menu: Menu, fresh: Option<Rect>, folded: bool) -> Option<Rect> {
    fresh.or_else(|| folded.then(|| remembered_anchor(ui, menu)).flatten())
}

fn rows_width(ui: &egui::Ui, labels: &[String]) -> f32 {
    let widest = labels
        .iter()
        .map(|label| {
            text_width(
                ui,
                label,
                patmos_kit::regular(patmos_kit::TextRole::Body.size()),
            )
        })
        .fold(0.0_f32, f32::max);
    widest + patmos_kit::space::MD * 2.0 + SLACK
}

/// The folded Menu: the seven roots. A root with a menu opens it beside the row.
fn show_fold(ui: &mut egui::Ui, metrics: Metrics, tr: &Tr, anchor: Rect, out: &mut TopOut) {
    let id = fold_id();
    let mut open = fold_is_open(ui.ctx());
    if !open {
        return;
    }
    let labels = root_labels(tr);
    let item_w = rows_width(ui, &labels);
    let theme = ui.theme();
    let ctx = ui.ctx().clone();
    let layer = ui.layer_id();
    let popup = egui::Popup::new(id, ctx.clone(), anchor, layer)
        .gap(0.0)
        .align(egui::RectAlign::BOTTOM_START)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .open_bool(&mut open);
    let _ = patmos_kit::Menu::new(item_w).show(popup, metrics, &theme, |body| {
        for (index, root) in ROOTS.iter().enumerate() {
            let response = body.item(&labels[index]).show();
            out.fold_rows.push(response.rect);
            let menu = root.menu();
            remember_anchor(&ctx, menu, response.rect);
            if response.intent.is_none() {
                continue;
            }
            let was_open = egui::Popup::is_id_open(&ctx, menu_id(menu));
            for other in [Menu::Run, Menu::Library, Menu::Settings, Menu::View] {
                if other != menu {
                    egui::Popup::close_id(&ctx, menu_id(other));
                }
            }
            if was_open {
                egui::Popup::close_id(&ctx, menu_id(menu));
            } else {
                egui::Popup::open_id(&ctx, menu_id(menu));
            }
        }
    });
    set_fold_open(&ctx, open);
}

/// Amber "on air" pill, then the open item and where it is. Nothing when nothing is live.
/// The live slot: `LIVE_W` wide (less when the room is narrower), flush with the room's right.
pub(crate) fn live_slot(room: Rect, metrics: Metrics) -> Rect {
    if room.width() <= 0.0 || room.height() <= 0.0 {
        return Rect::NOTHING;
    }
    let width = metrics.px(LIVE_W).min(room.width());
    Rect::from_min_max(Pos2::new(room.right() - width, room.top()), room.max)
}

fn mark_width(ui: &egui::Ui, metrics: Metrics, label: &str) -> f32 {
    text_width(ui, label, metrics.strong(TextRole::Small))
        + metrics.space(patmos_kit::space::SM) * 2.0
}

/// "Preto · F3" and "Congelado · F5", outlined, ending at `right`.
fn paint_marks(
    ui: &egui::Ui,
    room: Rect,
    mut right: f32,
    metrics: Metrics,
    marks: &[(bool, String)],
) {
    let theme = ui.theme();
    for (_, label) in marks.iter().filter(|(on, _)| *on) {
        let size = Vec2::new(
            mark_width(ui, metrics, label),
            metrics.px(patmos_kit::size::ICON) + metrics.space(patmos_kit::space::SM),
        );
        let chip = Rect::from_min_size(
            Pos2::new(right - size.x, room.center().y - size.y / 2.0),
            size,
        );
        ui.painter().rect_stroke(
            chip,
            metrics.radius(patmos_kit::radius::SM),
            egui::Stroke::new(1.0, theme.text.primary),
            egui::StrokeKind::Inside,
        );
        patmos_kit::paint_text(
            ui,
            chip.shrink2(Vec2::new(metrics.space(patmos_kit::space::SM), 0.0)),
            label,
            metrics.strong(TextRole::Small),
            theme.text.primary,
            Align2::CENTER_CENTER,
        );
        right = chip.left() - metrics.space(patmos_kit::space::SM);
    }
}

/// Right-aligned in the slot: "NO AR", the title (ellipsized), then the count flush right.
/// The count's end never moves; the pill sits just before the title.
/// The mark's width is the longer of "NO AR" and "Projeção desligada" with its icon, so
/// hiding the projection does not move the title.
fn on_air(
    ui: &mut egui::Ui,
    room: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &BarState<'_>,
    intents: &mut Vec<Intent>,
) -> Rect {
    let parts = on_air_parts(tr, state.title, state.place, state.projection);
    if parts.is_none() && !state.black && !state.frozen {
        return Rect::NOTHING;
    }
    let rect = live_slot(room, metrics);
    if rect.width() <= 0.0 {
        return Rect::NOTHING;
    }
    let marks = [
        (state.black, tr.t("bar-mark-black")),
        (state.frozen, tr.t("bar-mark-frozen")),
    ];
    let Some((pill, title, count)) = parts else {
        paint_marks(ui, rect, rect.right(), metrics, &marks);
        return rect;
    };
    let theme = ui.theme();
    let gap = metrics.space(patmos_kit::space::MD);
    let body = metrics.strong(TextRole::Body);
    let ink = if state.projection {
        theme.emphasis
    } else {
        theme.text.primary
    };
    let small = metrics.strong(TextRole::Small);
    let live_galley =
        ui.painter()
            .layout_no_wrap(tr.t("live-monitor-tag"), small.clone(), theme.surface.bg);
    let off_galley = ui.painter().layout_no_wrap(
        tr.t("tally-projection-off"),
        small.clone(),
        theme.text.primary,
    );
    let pill_pad = metrics.space(patmos_kit::space::SM);
    let icon = metrics.px(patmos_kit::size::ICON);
    let live_w = live_galley.size().x + pill_pad * 2.0;
    let off_w = off_galley.size().x + icon + pill_pad;
    let mark_w = live_w.max(off_w);
    let mark_h = live_galley.size().y.max(off_galley.size().y).max(icon) + pill_pad;
    let mut title_right = rect.right();
    if let Some(count) = count {
        let count_w = text_width(ui, &count, body.clone());
        let count_rect = Rect::from_min_max(
            Pos2::new((rect.right() - count_w).max(rect.left()), rect.top()),
            rect.max,
        );
        patmos_kit::paint_text(
            ui,
            count_rect,
            &count,
            body.clone(),
            ink,
            Align2::RIGHT_CENTER,
        );
        title_right = count_rect.left() - gap;
    }
    // The room for both wall marks is always kept, so turning one on moves nothing.
    let marks_w: f32 = marks
        .iter()
        .map(|(_, label)| mark_width(ui, metrics, label) + gap)
        .sum();
    let most = (title_right - rect.left() - mark_w - gap - marks_w).max(0.0);
    let title_w = text_width(ui, &title, body.clone()).min(most);
    let title_rect = Rect::from_min_max(
        Pos2::new(title_right - title_w, rect.top()),
        Pos2::new(title_right, rect.bottom()),
    );
    patmos_kit::paint_text(ui, title_rect, &title, body, ink, Align2::LEFT_CENTER);
    let mark_rect = Rect::from_min_size(
        Pos2::new(
            (title_rect.left() - gap - mark_w).max(rect.left()),
            rect.center().y - mark_h / 2.0,
        ),
        Vec2::new(mark_w, mark_h),
    );
    let pill_left = if state.projection {
        mark_rect.right() - live_w
    } else {
        mark_rect.left()
    };
    paint_marks(ui, rect, pill_left - gap, metrics, &marks);
    let painter = ui.painter().with_clip_rect(rect);
    if state.projection {
        let galley = ui.painter().layout_no_wrap(pill, small, theme.surface.bg);
        // The room is the longer mark's, so the title stays put. The pill keeps its own size
        // beside the title.
        let pill_rect = Rect::from_min_max(
            Pos2::new(mark_rect.right() - live_w, mark_rect.top()),
            mark_rect.max,
        );
        painter.rect_filled(
            pill_rect,
            metrics.radius(patmos_kit::radius::SM),
            theme.emphasis,
        );
        painter.galley(
            pill_rect.center() - galley.size() / 2.0,
            galley,
            theme.surface.bg,
        );
    } else {
        let icon_rect = Rect::from_min_size(
            Pos2::new(mark_rect.left(), mark_rect.center().y - icon / 2.0),
            Vec2::splat(icon),
        );
        patmos_kit::paint_icon(ui, icon_rect, Icon::Warning, metrics, theme.text.primary);
        let text_rect = Rect::from_min_max(
            Pos2::new(
                icon_rect.right() + metrics.space(patmos_kit::space::XS),
                mark_rect.top(),
            ),
            mark_rect.max,
        );
        patmos_kit::paint_text(
            ui,
            text_rect,
            &pill,
            small,
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let response = ui.interact(
            mark_rect,
            Id::unique(("top-bar", "tally-off")),
            egui::Sense::click(),
        );
        patmos_kit::name_button(&response, pill.clone());
        if response.clicked() {
            if state.projector_gone && !state.projection_hidden {
                intents.push(Intent::OpenTopic(Topic::Output));
            } else {
                intents.push(Intent::ToggleProjection);
            }
        }
    }
    rect
}

#[derive(Clone, Copy)]
enum Caption {
    Maximise,
    Close,
}

/// Maximise (restore when maximised) and close, flush right and the bar's full height.
/// There is no minimise: minimizing the operator window is the same hole as minimizing the output.
/// They talk to the window directly, like the drag in the bar's background.
fn paint_captions(ui: &mut egui::Ui, bar: Rect, metrics: Metrics, tr: &Tr) {
    let ctx = ui.ctx().clone();
    let maximised = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
    let width = metrics.px(CAPTION_W);
    let buttons = [Caption::Maximise, Caption::Close];
    let count = buttons.len() as f32;
    for (index, caption) in buttons.into_iter().enumerate() {
        let left = bar.right() - width * (count - index as f32);
        let rect = Rect::from_min_size(Pos2::new(left, bar.top()), Vec2::new(width, bar.height()));
        let response = ui.interact(
            rect,
            Id::unique(("top-bar", "caption", index)),
            egui::Sense::click(),
        );
        let close = matches!(caption, Caption::Close);
        patmos_kit::name_button(
            &response,
            tr.t(match caption {
                Caption::Close => "window-close",
                Caption::Maximise if maximised => "window-restore",
                Caption::Maximise => "window-maximize",
            }),
        );
        let (fill, ink) = match (response.hovered(), close) {
            (true, true) => (ui.theme().tones.danger.fill, ui.theme().tones.danger.text),
            (true, false) => (ui.theme().surface.hover, ui.theme().text.primary),
            (false, _) => (egui::Color32::TRANSPARENT, ui.theme().text.soft),
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 0, fill);
        paint_caption_glyph(
            painter,
            rect.center(),
            metrics.px(MARK_GAP),
            caption,
            maximised,
            ink,
        );
        if response.clicked() {
            ctx.send_viewport_cmd(match caption {
                Caption::Maximise => egui::ViewportCommand::Maximized(!maximised),
                Caption::Close => egui::ViewportCommand::Close,
            });
        }
    }
}

fn paint_caption_glyph(
    painter: &egui::Painter,
    center: Pos2,
    half: f32,
    caption: Caption,
    maximised: bool,
    ink: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.2, ink);
    match caption {
        Caption::Maximise if maximised => {
            // Two overlapping squares: the front one, and the corner of the one behind.
            let back =
                Rect::from_center_size(center + Vec2::new(1.5, -1.5), Vec2::splat(half * 1.6));
            let front =
                Rect::from_center_size(center + Vec2::new(-1.0, 1.0), Vec2::splat(half * 1.6));
            painter.line_segment([back.left_top(), back.right_top()], stroke);
            painter.line_segment([back.right_top(), back.right_bottom()], stroke);
            painter.rect_stroke(front, 0, stroke, egui::StrokeKind::Middle);
        }
        Caption::Maximise => {
            let square = Rect::from_center_size(center, Vec2::splat(half * 2.0));
            painter.rect_stroke(square, 0, stroke, egui::StrokeKind::Middle);
        }
        Caption::Close => {
            let corner = Vec2::splat(half);
            painter.line_segment([center - corner, center + corner], stroke);
            painter.line_segment(
                [
                    center + Vec2::new(-half, half),
                    center + Vec2::new(half, -half),
                ],
                stroke,
            );
        }
    }
}

/// One menu. `min_width` is the whole menu's width at scale 1 (0 for as wide as its entries).
#[allow(clippy::too_many_arguments)]
fn popup_menu(
    ui: &mut egui::Ui,
    metrics: Metrics,
    menu: Menu,
    anchor: Rect,
    align: egui::RectAlign,
    min_width: f32,
    entries: &[(&Entry, Option<bool>)],
    labels: &[String],
    out: &mut TopOut,
) {
    let id = menu_id(menu);
    if !egui::Popup::is_id_open(ui.ctx(), id) {
        return;
    }
    let chrome = (patmos_kit::space::SM + 1.0) * 2.0;
    let widest = labels
        .iter()
        .map(|label| {
            text_width(
                ui,
                label,
                patmos_kit::regular(patmos_kit::TextRole::Body.size()),
            )
        })
        .fold(0.0_f32, f32::max);
    let check = if entries.iter().any(|(_, check)| check.is_some()) {
        patmos_kit::MARK_W + patmos_kit::space::SM
    } else {
        0.0
    };
    let key_w = entries
        .iter()
        .filter_map(|(entry, _)| entry.key)
        .map(|key| {
            text_width(
                ui,
                key,
                patmos_kit::regular(patmos_kit::TextRole::Small.size()),
            ) + patmos_kit::space::SM
        })
        .fold(0.0, f32::max);
    let item_w =
        (widest + check + key_w + patmos_kit::space::MD * 2.0 + SLACK).max(min_width - chrome);
    let layer = ui.layer_id();
    let popup = egui::Popup::new(id, ui.ctx().clone(), anchor, layer)
        .gap(0.0)
        .align(align)
        .open_memory(None);
    let _ = patmos_kit::Menu::new(item_w).show(popup, metrics, &ui.theme(), |body| {
        for (index, ((entry, check), label)) in entries.iter().zip(labels).enumerate() {
            let response = body
                .item(label)
                .key(entry.key)
                .check(*check)
                .separator(index > 0 && separator_before(menu, index))
                .show();
            out.entries.push((entry.intent, response.rect));
            if response.intent.is_some() {
                out.intents.push(entry.intent);
            }
        }
    });
}

/// Where a menu starts a new group: "Novo/Nova" apart from the models, the panels apart from
/// the maintenance pages.
fn separator_before(menu: Menu, index: usize) -> bool {
    match menu {
        Menu::Library => index == 4 || index == 6,
        Menu::Settings => index == 4,
        Menu::Run | Menu::View => false,
    }
}

/// The Configurações entries. Every entry reserves the tick column, so the labels line up;
/// "Celular" is ticked while the phone remote is on.
fn settings_entries(marks: Marks) -> Vec<(&'static Entry, Option<bool>)> {
    SETTINGS_ENTRIES
        .iter()
        .enumerate()
        .map(|(index, entry)| (entry, Some(index == 0 && marks.phone.is_some())))
        .collect()
}

/// "Celular · ligado, 2" and "OBS · sem conexão" say what the tick and the dot mean.
fn settings_labels(tr: &Tr, marks: Marks) -> Vec<String> {
    SETTINGS_ENTRIES
        .iter()
        .map(|entry| match (entry.label_id, marks) {
            (
                "floating-phone",
                Marks {
                    phone: Some(seen), ..
                },
            ) => tr.t_args("menubar-phone-on", &[("n", seen.to_string())]),
            (
                "floating-obs",
                Marks {
                    obs_warning: true, ..
                },
            ) => tr.t("menubar-obs-warning"),
            ("floating-updates", Marks { update: true, .. }) => tr.t("menubar-updates-new"),
            _ => tr.t(entry.label_id),
        })
        .collect()
}

/// The dot on the Configurações root: amber or red, the worst row. A green or grey list
/// leaves the root plain.
fn root_dot(theme: &Theme, marks: Marks) -> Option<Color32> {
    super::settings::alert_color(theme, marks.alert)
}

/// One dot, inside the button, so the button's rectangle does not move.
fn paint_root_dot(ui: &egui::Ui, metrics: Metrics, button: Rect, color: Color32) {
    let d = metrics.px(ROOT_DOT);
    let inset = metrics.space(patmos_kit::space::XXS);
    let center = Pos2::new(
        (button.right() - inset - d * 0.5).max(button.left()),
        button.top() + inset + d * 0.5,
    );
    ui.painter().circle_filled(center, d * 0.5, color);
}

/// [`root_dot`] as the list the older tests walked.
#[cfg(test)]
fn root_dots(theme: &Theme, marks: Marks) -> Vec<Color32> {
    root_dot(theme, marks).into_iter().collect()
}

struct Spec {
    on: bool,
    enabled: bool,
    warm: bool,
    intent: Intent,
}

fn shortcut_specs(state: &BarState<'_>, flags: Enables) -> [Spec; SHORTCUT_COUNT] {
    [
        Spec {
            on: state.hide_text,
            enabled: flags.hide_text,
            warm: true,
            intent: Intent::HideText,
        },
        Spec {
            on: state.black,
            enabled: flags.black,
            warm: true,
            intent: Intent::Black,
        },
        Spec {
            on: state.hide_background,
            enabled: flags.hide_background,
            warm: true,
            intent: Intent::HideBackground,
        },
        Spec {
            on: state.frozen,
            // Lit means it works: something to hold, or a freeze to lift.
            enabled: state.wired.freeze && !state.recording && (state.on_output || state.frozen),
            warm: false,
            intent: Intent::Freeze,
        },
        Spec {
            on: state.announcements > 0,
            enabled: state.wired.announce && !state.recording && state.announcements > 0,
            warm: true,
            intent: Intent::StopAnnouncements,
        },
        // Never lit: reset is not a toggle. It stays enabled with nothing on the output, so
        // the key always does the same thing. Recording keeps the output where it is.
        Spec {
            on: false,
            enabled: !state.recording,
            warm: false,
            intent: Intent::Reset,
        },
        Spec {
            on: state.auto_running,
            enabled: state.wired.auto && flags.auto,
            warm: false,
            intent: Intent::Auto,
        },
    ]
}

/// Bar along the bottom of the Auto button. Waiting uses the warning colour.
pub(crate) fn auto_bar(theme: &Theme, button: Rect, mark: AutoMark) -> Option<AutoBar> {
    let (fraction, color) = match mark {
        AutoMark::Off => return None,
        AutoMark::Waiting => (1.0, theme.emphasis),
        AutoMark::Remaining(fraction) => (fraction.clamp(0.0, 1.0), theme.accent.base),
    };
    let inset = 3.0;
    let height = 3.0;
    let inner = (button.width() - inset * 2.0).max(0.0);
    let rect = Rect::from_min_size(
        Pos2::new(button.left() + inset, button.bottom() - height - 2.0),
        Vec2::new(inner * fraction, height),
    );
    Some(AutoBar { rect, color })
}

fn text_width(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, ui.theme().text.primary)
        .size()
        .x
}

#[cfg(test)]
mod tests {
    const PANEL_ROW_H: f32 = 36.0;
    /// How many commands the bottom bar draws: Auto only while [`AUTO_SHOWN`].
    const SHORTCUT_SHOWN: usize = if AUTO_SHOWN {
        SHORTCUT_COUNT
    } else {
        SHORTCUT_AUTO
    };
    /// Those, and Search before them.
    const BOTTOM_SHOWN: usize = SHORTCUT_SHOWN + 1;
    /// The bottom bar, and where its commands start: the run order column plus `space::LG`.
    const BOTTOM_ROW_H: f32 = super::super::shell::BOTTOM_H;
    const COMMANDS_X: f32 = 252.0 + 16.0;
    use super::super::settings::Alert;
    use super::super::{SizeChoice, window_metrics};
    use super::*;

    fn idle<'a>() -> BarState<'a> {
        BarState {
            kind: Kind::Nothing,
            motion: Motion {
                previous: false,
                next: false,
            },
            auto_running: false,
            auto_mark: AutoMark::Off,
            recording: false,
            next_item: false,
            black: false,
            hide_text: false,
            hide_background: false,
            title: None,
            place: None,
            panel: true,
            live_monitor: true,
            preview: false,
            graph: false,
            projection: true,
            projection_hidden: false,
            projector_gone: false,
            run_order: true,
            frozen: false,
            announcements: 0,
            on_output: false,
            wired: Wired {
                auto: false,
                freeze: false,
                announce: false,
            },
            floating: Floating::default(),
            marks: Marks::default(),
            native_menu: false,
            window_drag: false,
            left_inset: 0.0,
            captions: false,
        }
    }

    #[test]
    fn enabled_states_follow_what_is_live_and_recording() {
        let still = Motion {
            previous: false,
            next: false,
        };
        let moving = Motion {
            previous: true,
            next: true,
        };
        let off = enables(Kind::Nothing, still, false, false, false);
        assert!(!off.previous && !off.next && !off.black);
        assert!(!off.hide_text && !off.hide_background && !off.auto);

        let announcing = enables(Kind::Nothing, still, false, false, true);
        assert!(announcing.black);
        assert!(!announcing.previous && !announcing.next);

        let running_idle = enables(Kind::Nothing, still, true, false, false);
        assert!(running_idle.auto);
        assert!(!running_idle.black);

        let song = enables(Kind::Song, moving, false, false, true);
        assert!(song.previous && song.next && song.black);
        assert!(song.hide_text && song.hide_background && song.auto);

        let at_start = enables(
            Kind::Song,
            Motion {
                previous: false,
                next: true,
            },
            false,
            false,
            false,
        );
        assert!(!at_start.previous && at_start.next);

        let deck = enables(Kind::Deck { interval: true }, moving, false, false, true);
        assert!(deck.previous && deck.next && deck.black && deck.auto);
        assert!(!deck.hide_text && !deck.hide_background);

        let deck_fixed = enables(Kind::Deck { interval: false }, moving, false, false, false);
        assert!(!deck_fixed.auto);
        let deck_stop = enables(Kind::Deck { interval: false }, moving, true, false, false);
        assert!(deck_stop.auto && !deck_stop.hide_text);

        let video = enables(Kind::Video, moving, true, false, true);
        assert!(video.black);
        assert!(!video.previous && !video.next && !video.hide_text && !video.auto);

        let recording = enables(Kind::Song, moving, true, true, true);
        assert!(!recording.previous && !recording.next);
        assert!(recording.black);
        assert!(!recording.hide_text && !recording.hide_background && !recording.auto);
    }

    #[test]
    fn status_texts() {
        let pt = Tr::new("pt-BR");
        let en = Tr::new("en");

        assert_eq!(on_air_parts(&pt, None, None, true), None);
        assert_eq!(on_air_parts(&en, None, None, true), None);
        assert_eq!(on_air_parts(&pt, Some(""), None, true), None);
        assert_eq!(
            on_air_parts(&pt, Some("Graça"), Some((1, 3)), true),
            Some((
                "NO AR".to_owned(),
                "Graça".to_owned(),
                Some("2 / 3".to_owned())
            ))
        );
        assert_eq!(
            on_air_parts(&en, Some("Grace"), Some((0, 4)), true),
            Some((
                "ON AIR".to_owned(),
                "Grace".to_owned(),
                Some("1 / 4".to_owned())
            ))
        );
        assert_eq!(
            on_air_parts(&en, Some("Grace"), None, true),
            Some(("ON AIR".to_owned(), "Grace".to_owned(), None))
        );
        assert_eq!(
            on_air_parts(&pt, Some("Graça"), Some((1, 3)), false),
            Some((
                "Projeção desligada".to_owned(),
                "Graça".to_owned(),
                Some("2 / 3".to_owned())
            ))
        );
    }

    fn live_song<'a>(title: &'a str) -> BarState<'a> {
        let mut state = idle();
        state.kind = Kind::Song;
        state.title = Some(title);
        state.place = Some((1, 3));
        state
    }

    fn fills_in(ctx: &egui::Context, layer: egui::LayerId, rect: Rect) -> Vec<Color32> {
        fn walk(shape: &egui::Shape, rect: Rect, found: &mut Vec<Color32>) {
            match shape {
                egui::Shape::Rect(painted)
                    if painted.fill != Color32::TRANSPARENT && rect.intersects(painted.rect) =>
                {
                    found.push(painted.fill);
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, rect, found);
                    }
                }
                _ => {}
            }
        }
        ctx.graphics(|layers| {
            let mut found = Vec::new();
            if let Some(list) = layers.get(layer) {
                for clipped in list.all_entries() {
                    walk(&clipped.shape, rect, &mut found);
                }
            }
            found
        })
    }

    #[test]
    fn the_tally_says_projection_off_when_the_church_cannot_see() {
        for lang in ["pt-BR", "en"] {
            let harness = Harness::new(1280.0, 680.0, lang);
            let tr = Tr::new(lang);
            let shown = live_song(if lang == "en" { "Grace" } else { "Graça" });
            let mut hidden = shown;
            hidden.projection = false;
            hidden.projection_hidden = true;
            let shown_out = harness.settle(&shown);
            let hidden_out = harness.settle(&hidden);
            assert_eq!(
                shown_out.live, hidden_out.live,
                "{lang}: the live slot moved"
            );
            let shown_texts = harness.texts_in(&shown, shown_out.live);
            let hidden_texts = harness.texts_in(&hidden, hidden_out.live);
            assert!(
                shown_texts
                    .iter()
                    .any(|text| text == &tr.t("live-monitor-tag")),
                "{lang} shown: {shown_texts:?}"
            );
            assert!(
                !shown_texts
                    .iter()
                    .any(|text| text == &tr.t("tally-projection-off")),
                "{lang} shown still says the projection is off: {shown_texts:?}"
            );
            assert!(
                hidden_texts
                    .iter()
                    .any(|text| text == &tr.t("tally-projection-off")),
                "{lang} hidden: {hidden_texts:?}"
            );
            assert!(
                !hidden_texts
                    .iter()
                    .any(|text| text == &tr.t("live-monitor-tag")),
                "{lang} hidden still says live: {hidden_texts:?}"
            );
            assert!(
                hidden_texts
                    .iter()
                    .any(|text| text.contains(Icon::Warning.glyph())),
                "{lang} hidden has no warning icon: {hidden_texts:?}"
            );
            let theme = Theme::patmos();
            let mut shown_fills = Vec::new();
            let mut hidden_fills = Vec::new();
            harness
                .ctx
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, harness.size)),
                        ..Default::default()
                    },
                    |ui| {
                        let bar = Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(harness.size.x, harness.metrics().px(PANEL_ROW_H)),
                        );
                        let _ = show(ui, bar, harness.metrics(), &tr, &shown);
                        shown_fills = fills_in(ui.ctx(), ui.layer_id(), shown_out.live);
                    },
                )
                .drop_without_applying_deltas();
            harness
                .ctx
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, harness.size)),
                        ..Default::default()
                    },
                    |ui| {
                        let bar = Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(harness.size.x, harness.metrics().px(PANEL_ROW_H)),
                        );
                        let _ = show(ui, bar, harness.metrics(), &tr, &hidden);
                        hidden_fills = fills_in(ui.ctx(), ui.layer_id(), hidden_out.live);
                    },
                )
                .drop_without_applying_deltas();
            assert!(
                shown_fills.contains(&theme.emphasis),
                "{lang} shown has no amber tally: {shown_fills:?}"
            );
            assert!(
                !hidden_fills.contains(&theme.emphasis),
                "{lang} hidden still paints amber: {hidden_fills:?}"
            );
            let off = tr.t("tally-projection-off");
            let mark = harness.text_at(&hidden, hidden_out.live, &off);
            let click = harness.click(&hidden, mark);
            assert!(
                click.intents.contains(&Intent::ToggleProjection),
                "{lang} click on the off tally: {:?}",
                click.intents
            );
            let shown_click = harness.click(&shown, shown_out.live.right_center());
            assert!(
                !shown_click.intents.contains(&Intent::ToggleProjection),
                "{lang} click on AO VIVO hid the projection"
            );
        }
    }

    #[test]
    fn a_click_on_the_off_tally_opens_telas_when_the_projector_is_gone() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        let tr = Tr::new("pt-BR");
        let mut gone = live_song("Graça");
        gone.projection = false;
        gone.projector_gone = true;
        let out = harness.settle(&gone);
        let off = tr.t("tally-projection-off");
        let mark = harness.text_at(&gone, out.live, &off);
        let click = harness.click(&gone, mark);
        assert!(
            click.intents.contains(&Intent::OpenTopic(Topic::Output)),
            "projector gone: {:?}",
            click.intents
        );
        assert!(
            !click.intents.contains(&Intent::ToggleProjection),
            "projector gone toggled F7: {:?}",
            click.intents
        );

        gone.projection_hidden = true;
        let both = harness.click(&gone, mark);
        assert!(
            both.intents.contains(&Intent::ToggleProjection),
            "F7 off shows the projection first: {:?}",
            both.intents
        );
        assert!(
            !both.intents.contains(&Intent::OpenTopic(Topic::Output)),
            "F7 off opened Telas first: {:?}",
            both.intents
        );
    }

    #[test]
    fn the_longer_off_tally_fits_with_a_long_title() {
        let long = "A very long song title that must ellipsize beside the tally";
        for lang in ["pt-BR", "en"] {
            for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
                let harness = Harness::new(w, h, lang);
                let tr = Tr::new(lang);
                let mut state = live_song(long);
                state.projection = false;
                let out = harness.settle(&state);
                let texts = harness.texts_in(&state, out.live);
                let label = tr.t("tally-projection-off");
                assert!(
                    texts.iter().any(|text| text == &label),
                    "{lang} {w}x{h}: the off tally was cut: {texts:?}"
                );
                assert!(
                    out.live.width() > 0.0 && out.status.contains_rect(out.live),
                    "{lang} {w}x{h}: live slot {:?}",
                    out.live
                );
            }
        }
    }

    #[test]
    fn auto_button_bar_shows_time_left_and_waiting() {
        let button = Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 32.0));
        assert!(auto_bar(&Theme::patmos(), button, AutoMark::Off).is_none());

        let left =
            auto_bar(&Theme::patmos(), button, AutoMark::Remaining(0.25)).expect("time left");
        assert_eq!(left.color, Theme::patmos().accent.base);
        assert!(
            (left.rect.width() - 94.0 * 0.25).abs() < 0.01,
            "{}",
            left.rect.width()
        );
        assert!(left.rect.bottom() <= button.bottom());
        assert!(left.rect.top() >= button.top());

        let waiting = auto_bar(&Theme::patmos(), button, AutoMark::Waiting).expect("waiting");
        assert_eq!(waiting.color, Theme::patmos().emphasis);
        assert!((waiting.rect.width() - 94.0).abs() < 0.01);
        assert!(waiting.rect.bottom() <= button.bottom());
    }

    fn text_pos(
        ctx: &egui::Context,
        layer: egui::LayerId,
        rect: Rect,
        label: &str,
    ) -> Option<Pos2> {
        fn walk(shape: &egui::Shape, rect: Rect, label: &str, found: &mut Option<Pos2>) {
            match shape {
                egui::Shape::Text(text)
                    if rect.contains(text.pos) && text.galley.text() == label =>
                {
                    *found = Some(text.pos + text.galley.size() / 2.0);
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, rect, label, found);
                    }
                }
                _ => {}
            }
        }
        ctx.graphics(|layers| {
            let mut found = None;
            if let Some(list) = layers.get(layer) {
                for clipped in list.all_entries() {
                    walk(&clipped.shape, rect, label, &mut found);
                }
            }
            found
        })
    }

    /// Painted strings whose origin sits inside `rect`. Nested shape lists count too.
    fn texts_inside(ctx: &egui::Context, layer: egui::LayerId, rect: Rect) -> Vec<String> {
        fn walk(shape: &egui::Shape, rect: Rect, found: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) if rect.contains(text.pos) => {
                    found.push(text.galley.text().to_owned());
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, rect, found);
                    }
                }
                _ => {}
            }
        }
        ctx.graphics(|layers| {
            let mut found = Vec::new();
            if let Some(list) = layers.get(layer) {
                for clipped in list.all_entries() {
                    walk(&clipped.shape, rect, &mut found);
                }
            }
            found
        })
    }

    /// A context that survives between frames, so popups and clicks see the previous layout.
    /// The top bar and the bottom bar's commands, as the frame draws them.
    fn draw_bars(
        ui: &mut egui::Ui,
        size: Vec2,
        metrics: Metrics,
        tr: &Tr,
        state: &BarState<'_>,
        auto: bool,
    ) -> TopOut {
        let bar = Rect::from_min_size(Pos2::ZERO, Vec2::new(size.x, metrics.px(PANEL_ROW_H)));
        let mut out = show(ui, bar, metrics, tr, state);
        let commands = Rect::from_min_max(
            Pos2::new(metrics.px(COMMANDS_X), size.y - metrics.px(BOTTOM_ROW_H)),
            Pos2::new(size.x, size.y),
        );
        super::commands(ui, commands, metrics, tr, state, &mut out, auto);
        out
    }

    /// [`draw_bars`] with Anterior and Próximo at the bottom bar's right end.
    fn draw_bars_with_steps(
        ui: &mut egui::Ui,
        size: Vec2,
        metrics: Metrics,
        tr: &Tr,
        state: &BarState<'_>,
        page: bool,
    ) -> TopOut {
        let mut out = draw_bars(ui, size, metrics, tr, state, AUTO_SHOWN);
        let commands = Rect::from_min_max(
            Pos2::new(metrics.px(COMMANDS_X), size.y - metrics.px(BOTTOM_ROW_H)),
            Pos2::new(size.x, size.y),
        );
        super::show_steps(ui, commands, metrics, tr, state, page, &mut out);
        out
    }

    /// One frame of the bars, with a page open or not; clicks `at` when given.
    fn steps_frame(
        ctx: &egui::Context,
        size: Vec2,
        lang: &str,
        state: &BarState<'_>,
        page: bool,
        at: Option<Pos2>,
    ) -> TopOut {
        let metrics = window_metrics(size, SizeChoice::Auto);
        let tr = Tr::new(lang);
        let events = at.map_or_else(Vec::new, |pos| {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            vec![egui::Event::PointerMoved(pos), button(true), button(false)]
        });
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| out = Some(draw_bars_with_steps(ui, size, metrics, &tr, state, page)),
        )
        .drop_without_applying_deltas();
        out.expect("bars")
    }

    fn moving(kind: Kind) -> BarState<'static> {
        let mut state = idle();
        state.kind = kind;
        state.on_output = true;
        state.motion = Motion {
            previous: true,
            next: true,
        };
        state
    }

    #[test]
    fn anterior_and_proximo_never_move_and_clear_the_other_commands() {
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0), (1920.0, 1080.0)] {
            for lang in ["pt-BR", "en"] {
                let size = Vec2::new(w, h);
                let metrics = window_metrics(size, SizeChoice::Auto);
                let ctx = egui::Context::default();
                crate::operator::apply_style(&ctx);
                let mut black = moving(Kind::Song);
                black.black = true;
                let states = [
                    ("nothing", idle()),
                    ("song", moving(Kind::Song)),
                    ("deck", moving(Kind::Deck { interval: false })),
                    ("video", moving(Kind::Video)),
                    ("black", black),
                ];
                let mut first: Option<Vec<Rect>> = None;
                for (name, state) in &states {
                    for page in [false, true] {
                        let _ = steps_frame(&ctx, size, lang, state, page, None);
                        let out = steps_frame(&ctx, size, lang, state, page, None);
                        // The large three, and the last key before them.
                        let count = out.placed.len();
                        let steps = out.placed[count - 2..].to_vec();
                        let last_key = out.placed[count - 3];
                        assert!(
                            steps[0].left() >= last_key.right(),
                            "{w}x{h} {lang} {name}: {last_key:?} under {steps:?}"
                        );
                        assert_eq!(steps[1].height(), metrics.px(patmos_kit::size::CONTROL));
                        assert!(steps[1].width() > steps[0].width());
                        let now = vec![
                            steps[0],
                            steps[1],
                            out.placed[count - 2 - SHORTCUT_SHOWN + SHORTCUT_ALL],
                        ];
                        let still = first.get_or_insert_with(|| now.clone());
                        assert_eq!(&now, still, "{w}x{h} {lang} {name} page={page}");
                    }
                }
            }
        }
    }

    #[test]
    fn anterior_and_proximo_send_their_command_only_when_there_is_somewhere_to_go() {
        let size = Vec2::new(1280.0, 680.0);
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let asked = |state: &BarState<'_>, step: usize| {
            let _ = steps_frame(&ctx, size, "pt-BR", state, false, None);
            let out = steps_frame(&ctx, size, "pt-BR", state, false, None);
            let at = out.placed[out.placed.len() - 2 + step].center();
            steps_frame(&ctx, size, "pt-BR", state, false, Some(at)).intents
        };
        for kind in [Kind::Song, Kind::Deck { interval: false }] {
            let state = moving(kind);
            assert_eq!(asked(&state, 0), vec![Intent::PreviousSlide]);
            assert_eq!(asked(&state, 1), vec![Intent::NextSlide]);
        }
        let mut last = moving(Kind::Song);
        last.motion.next = false;
        assert!(asked(&last, 1).is_empty());
        assert_eq!(asked(&last, 0), vec![Intent::PreviousSlide]);
        let mut start = moving(Kind::Song);
        start.motion.previous = false;
        assert!(asked(&start, 0).is_empty());
        for state in [idle(), moving(Kind::Video)] {
            assert!(asked(&state, 0).is_empty() && asked(&state, 1).is_empty());
        }
    }

    #[test]
    fn the_steps_show_the_arrows_and_the_alt_keys_while_a_page_is_open() {
        let size = Vec2::new(1280.0, 680.0);
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let state = moving(Kind::Song);
        let metrics = window_metrics(size, SizeChoice::Auto);
        let tr = Tr::new("pt-BR");
        for (page, keys) in [
            (false, [STEP_KEY_PREVIOUS, STEP_KEY_NEXT]),
            (true, [PAGE_KEY_PREVIOUS, PAGE_KEY_NEXT]),
        ] {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| {
                    let out = draw_bars_with_steps(ui, size, metrics, &tr, &state, page);
                    let steps = &out.placed[out.placed.len() - 2..];
                    for (rect, (word, key)) in steps
                        .iter()
                        .zip(["Anterior", "Próximo"].into_iter().zip(keys))
                    {
                        let texts = texts_inside(ui.ctx(), ui.layer_id(), *rect);
                        assert!(texts.iter().any(|text| text == word), "{texts:?}");
                        assert!(texts.iter().any(|text| text == key), "{texts:?}");
                    }
                },
            )
            .drop_without_applying_deltas();
        }
    }

    struct Harness {
        ctx: egui::Context,
        size: Vec2,
        lang: &'static str,
        /// Draw Auto, as if [`AUTO_SHOWN`] were on.
        auto: bool,
    }

    impl Harness {
        fn new(width: f32, height: f32, lang: &'static str) -> Self {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            Self {
                ctx,
                size: Vec2::new(width, height),
                lang,
                auto: AUTO_SHOWN,
            }
        }

        /// The same harness with Auto drawn, for the tests that cover it.
        fn with_auto(mut self) -> Self {
            self.auto = true;
            self
        }

        fn metrics(&self) -> Metrics {
            window_metrics(self.size, SizeChoice::Auto)
        }

        fn frame(&self, state: &BarState<'_>, events: Vec<egui::Event>) -> TopOut {
            let mut out = None;
            let metrics = self.metrics();
            let tr = Tr::new(self.lang);
            self.ctx
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        out = Some(draw_bars(ui, self.size, metrics, &tr, state, self.auto));
                    },
                )
                .drop_without_applying_deltas();
            out.expect("menu bar")
        }

        fn settle(&self, state: &BarState<'_>) -> TopOut {
            let mut out = self.frame(state, Vec::new());
            for _ in 0..3 {
                out = self.frame(state, Vec::new());
            }
            out
        }

        /// Circles painted on the Configurações root, read on the same frame that drew it.
        fn circles_on_settings(&self, state: &BarState<'_>) -> (Rect, Vec<Color32>) {
            let metrics = self.metrics();
            let tr = Tr::new(self.lang);
            let mut found = (Rect::NOTHING, Vec::new());
            for _ in 0..4 {
                self.ctx
                    .run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                            ..Default::default()
                        },
                        |ui| {
                            let out = draw_bars(ui, self.size, metrics, &tr, state, self.auto);
                            let settings = out.placed[Root::Settings as usize];
                            found = (settings, circles_inside(ui.ctx(), ui.layer_id(), settings));
                        },
                    )
                    .drop_without_applying_deltas();
            }
            found
        }

        /// The label painted on each shortcut, left to right. The key cap is not the label.
        fn shortcut_labels_drawn(&self, state: &BarState<'_>) -> Vec<String> {
            let metrics = self.metrics();
            let tr = Tr::new(self.lang);
            let mut labels = Vec::new();
            self.ctx
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                        ..Default::default()
                    },
                    |ui| {
                        let out = draw_bars(ui, self.size, metrics, &tr, state, self.auto);
                        let first = out.placed.len() - SHORTCUT_SHOWN;
                        let layer = ui.layer_id();
                        labels = (0..SHORTCUT_SHOWN)
                            .map(|index| {
                                let rect = out.placed[first + index];
                                let key = SHORTCUT_KEYS[index];
                                texts_inside(ui.ctx(), layer, rect)
                                    .into_iter()
                                    .find(|text| text != key)
                                    .unwrap_or_default()
                            })
                            .collect();
                    },
                )
                .drop_without_applying_deltas();
            labels
        }

        /// Where `label` was painted inside a bottom-bar shortcut.
        fn shortcut_text_at(&self, state: &BarState<'_>, rect: Rect, label: &str) -> Pos2 {
            let metrics = self.metrics();
            let tr = Tr::new(self.lang);
            let mut found = None;
            self.ctx
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                        ..Default::default()
                    },
                    |ui| {
                        let _ = draw_bars(ui, self.size, metrics, &tr, state, self.auto);
                        found = text_pos(ui.ctx(), ui.layer_id(), rect, label);
                    },
                )
                .drop_without_applying_deltas();
            found.unwrap_or_else(|| panic!("{label} was not painted in {rect:?}"))
        }

        /// Where `label` was painted inside `rect`.
        fn text_at(&self, state: &BarState<'_>, rect: Rect, label: &str) -> Pos2 {
            let metrics = self.metrics();
            let tr = Tr::new(self.lang);
            let mut found = None;
            self.ctx
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                        ..Default::default()
                    },
                    |ui| {
                        let bar = Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(self.size.x, metrics.px(PANEL_ROW_H)),
                        );
                        let _ = show(ui, bar, metrics, &tr, state);
                        found = text_pos(ui.ctx(), ui.layer_id(), rect, label);
                    },
                )
                .drop_without_applying_deltas();
            found.unwrap_or_else(|| panic!("{label} was not painted in {rect:?}"))
        }

        /// Painted strings inside `rect` on a fresh frame of `state`.
        fn texts_in(&self, state: &BarState<'_>, rect: Rect) -> Vec<String> {
            let metrics = self.metrics();
            let tr = Tr::new(self.lang);
            let mut found = Vec::new();
            self.ctx
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                        ..Default::default()
                    },
                    |ui| {
                        let bar = Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(self.size.x, metrics.px(PANEL_ROW_H)),
                        );
                        let _ = show(ui, bar, metrics, &tr, state);
                        found = texts_inside(ui.ctx(), ui.layer_id(), rect);
                    },
                )
                .drop_without_applying_deltas();
            found
        }

        /// Clicks and returns what that frame asked for.
        fn click(&self, state: &BarState<'_>, pos: Pos2) -> TopOut {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            let out = self.frame(
                state,
                vec![egui::Event::PointerMoved(pos), button(true), button(false)],
            );
            // Let a popup that was opened or closed by the click settle.
            self.frame(state, Vec::new());
            out
        }
    }

    /// Ghost `Size::Sm` width: the small label plus `MD` padding on each side.
    fn fit_root_width(harness: &Harness, metrics: Metrics, label: &str) -> f32 {
        let mut text = 0.0_f32;
        harness
            .ctx
            .run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, harness.size)),
                    ..Default::default()
                },
                |ui| {
                    text = text_width(
                        ui,
                        label,
                        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
                    );
                },
            )
            .drop_without_applying_deltas();
        (text + metrics.px(patmos_kit::space::MD) * 2.0).ceil()
    }

    #[test]
    fn the_roots_stay_unfolded_from_1100_up() {
        // 825×680 is 1100 design points at the smallest scale. 1280 and 1920×1080 stay above it.
        for (width, height) in [(825.0, 680.0), (1280.0, 680.0), (1920.0, 1080.0)] {
            for lang in ["pt-BR", "en"] {
                let harness = Harness::new(width, height, lang);
                let metrics = harness.metrics();
                assert!(
                    width / metrics.scale + 0.01 >= MENUS_FOLD_W,
                    "{width}x{height} folds"
                );
                let tr = Tr::new(lang);
                let state = idle();
                let out = harness.settle(&state);
                assert_eq!(out.placed.len(), ROOTS.len() + BOTTOM_SHOWN);
                let run_label = tr.t("menubar-run");
                assert!(
                    harness
                        .texts_in(&state, out.placed[0])
                        .iter()
                        .any(|text| text == &run_label),
                    "{lang}: the first root is not {run_label}"
                );
                let pad = metrics.space(patmos_kit::space::LG);
                assert!(
                    (out.logo.left() - pad).abs() < 0.01,
                    "{lang}: the mark starts at {pad}"
                );
                assert!((out.logo.width() - metrics.px(LOGO)).abs() < 0.01);
                assert!((out.logo.height() - metrics.px(LOGO)).abs() < 0.01);
                let bar_mid = metrics.px(PANEL_ROW_H) * 0.5;
                assert!(
                    (out.logo.center().y - bar_mid).abs() < 0.5,
                    "{lang}: mark centred"
                );
                let gap = metrics.space(patmos_kit::space::SM);
                assert!(
                    (out.brand.left() - (out.logo.right() + gap)).abs() < 0.01,
                    "{lang}: Patmos follows the mark"
                );
                assert!((out.brand.width() - metrics.px(BRAND_W)).abs() < 0.01);
                assert!(
                    out.brand.right() <= out.placed[0].left() + 0.5,
                    "{lang}: Patmos sits before the first root"
                );
                let control = metrics.px(patmos_kit::size::CONTROL_SM);
                let bar_h = metrics.px(PANEL_ROW_H);
                assert!((out.placed[0].height() - control).abs() < 0.001);
                assert!((out.placed[0].top() - (bar_h - control) * 0.5).abs() < 0.01);
                for (index, root) in ROOTS.iter().enumerate() {
                    let label = tr.t(root.label_id());
                    let placed = out.placed[index];
                    let expected = fit_root_width(&harness, metrics, &label);
                    assert!(
                        (placed.width() - expected).abs() < 0.5,
                        "{lang} root {index} '{label}' is {} wide, fit is {expected}",
                        placed.width()
                    );
                    assert!(
                        (placed.top() - out.placed[0].top()).abs() < 0.001
                            && (placed.height() - control).abs() < 0.001,
                        "{lang}: root {index} is not on the same row"
                    );
                    if index > 0 {
                        assert!(
                            placed.left() + 0.01 >= out.placed[index - 1].right(),
                            "{lang}: roots are not left to right"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn menus_fold_under_1100_and_not_at_1100() {
        for lang in ["pt-BR", "en"] {
            // Under 1280 px the scale falls, so the 1100-point fold sits near 825 px.
            let under = Harness::new(824.0, 680.0, lang);
            assert!(824.0 / under.metrics().scale < MENUS_FOLD_W);
            let state = idle();
            let folded = under.settle(&state);
            assert_eq!(folded.placed.len(), 1 + BOTTOM_SHOWN);
            let menu = under.texts_in(&state, folded.placed[0]);
            assert!(
                menu.iter().any(|text| text == "Menu"),
                "{lang}: folded button is {menu:?}"
            );

            let at = Harness::new(825.0, 680.0, lang);
            assert!((825.0 / at.metrics().scale - MENUS_FOLD_W).abs() < 0.01);
            let open = at.settle(&state);
            assert_eq!(open.placed.len(), ROOTS.len() + BOTTOM_SHOWN);
            let first = Tr::new(lang).t("menubar-run");
            assert!(
                at.texts_in(&state, open.placed[0])
                    .iter()
                    .any(|text| text == &first),
                "{lang}: 1100 design points still shows {first}"
            );
        }
    }

    #[test]
    fn the_system_menus_hold_every_entry_the_window_menus_hold() {
        let defs = menu_defs();
        let titles: Vec<_> = defs.iter().map(|def| def.title_id).collect();
        assert_eq!(
            titles,
            [
                "menubar-run",
                "menubar-library",
                "menubar-settings",
                "menubar-view",
            ]
        );
        let intents: Vec<_> = defs
            .iter()
            .flat_map(|def| def.items.iter().map(|item| item.intent))
            .collect();
        let from = |entries: &[Entry]| entries.iter().map(|entry| entry.intent).collect::<Vec<_>>();
        for entries in [
            from(&RUN_ENTRIES),
            from(&LIBRARY_ENTRIES),
            from(&SETTINGS_ENTRIES),
            from(&VIEW_ENTRIES),
        ] {
            for intent in entries {
                if !GRAPH_SHOWN && intent == Intent::Graph {
                    assert!(!intents.contains(&intent), "the hidden graph is in a menu");
                    continue;
                }
                assert!(intents.contains(&intent), "{intent:?} is not in a menu");
            }
        }
        // Every title and entry has wording in both languages.
        for lang in ["pt-BR", "en"] {
            let tr = Tr::new(lang);
            for def in &defs {
                for id in std::iter::once(def.title_id).chain(def.items.iter().map(|i| i.label_id))
                {
                    assert_ne!(tr.t(id), id, "{lang}: no wording for {id}");
                }
            }
        }
    }

    #[test]
    fn the_view_menu_and_celular_carry_ticks() {
        let defs = menu_defs();
        let ticks = |title: &str| -> Vec<Option<Tick>> {
            defs.iter()
                .find(|def| def.title_id == title)
                .expect("menu")
                .items
                .iter()
                .map(|item| item.tick)
                .collect()
        };
        assert_eq!(
            ticks("menubar-view"),
            [
                Some(Tick::Panel),
                Some(Tick::LiveMonitor),
                Some(Tick::Preview),
                Some(Tick::Graph),
                Some(Tick::Projection),
                // "Atalhos" has no tick.
                None,
            ]
            .into_iter()
            .filter(|tick| GRAPH_SHOWN || *tick != Some(Tick::Graph))
            .collect::<Vec<_>>()
        );
        assert!(Tick::ALL.contains(&Tick::Graph));
        assert_eq!(ticks("menubar-settings")[0], Some(Tick::Phone));
        assert!(ticks("menubar-settings")[1..].iter().all(Option::is_none));
        let mut state = idle();
        state.panel = true;
        state.preview = false;
        assert!(tick_on(Tick::Panel, &state));
        assert!(!tick_on(Tick::Preview, &state));
        assert!(!tick_on(Tick::Graph, &idle()));
        state.graph = true;
        assert!(tick_on(Tick::Graph, &state));
        assert!(tick_on(Tick::Projection, &idle()));
        state.projection = false;
        assert!(!tick_on(Tick::Projection, &state));
        assert!(!tick_on(Tick::Phone, &state));
    }

    #[test]
    fn a_title_strip_with_native_menus_draws_only_the_shortcuts_after_the_window_buttons() {
        for lang in ["pt-BR", "en"] {
            let harness = Harness::new(1280.0, 680.0, lang);
            let mut state = idle();
            state.native_menu = true;
            state.window_drag = true;
            state.left_inset = LIGHTS_W;
            let out = harness.settle(&state);
            assert_eq!(out.placed.len(), BOTTOM_SHOWN, "{lang}: only the shortcuts");
            let first = out
                .placed
                .iter()
                .map(|rect| rect.left())
                .fold(f32::MAX, f32::min);
            assert!(first > LIGHTS_W, "{lang}: a shortcut starts at {first}");
            // The commands are in the bottom bar, not in the title strip.
            for rect in &out.placed {
                assert!(
                    rect.top() >= 680.0 - BOTTOM_ROW_H - 0.01,
                    "{lang}: {rect:?}"
                );
            }
            // No menu is open, and nothing asks for one.
            assert!(out.entries.is_empty());
        }
    }

    #[test]
    fn caption_buttons_take_the_right_end_and_the_shortcuts_stop_before_them() {
        for (lang, width) in [("pt-BR", 1040.0), ("en", 1040.0), ("pt-BR", 1280.0)] {
            let harness = Harness::new(width, 510.0, lang);
            let mut state = idle();
            state.window_drag = true;
            state.captions = true;
            let out = harness.settle(&state);
            let button = harness.metrics().px(CAPTION_W);
            // Two caption buttons: maximise and close. A third would be minimise.
            let captions_left = width - button * 2.0;
            assert!(
                out.status.right() <= captions_left + 0.01,
                "{lang}: the status ends at {} over the window buttons at {captions_left}",
                out.status.right()
            );
            let folded = width / harness.metrics().scale < MENUS_FOLD_W;
            let menus = if folded { 1 } else { ROOTS.len() };
            assert_eq!(out.placed.len(), menus + BOTTOM_SHOWN);
            let last_root = out.placed[out.placed.len() - BOTTOM_SHOWN - 1].right();
            assert!(
                last_root <= out.status.left() + 0.01,
                "{lang}: the bar is crowded at {width}: roots end {last_root}, status starts {}",
                out.status.left()
            );
        }
    }

    #[test]
    fn the_status_room_grows_when_the_menus_leave_the_bar() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        let with_roots = harness.settle(&idle());
        let mut state = idle();
        state.native_menu = true;
        state.window_drag = true;
        state.left_inset = LIGHTS_W;
        let without = harness.settle(&state);
        let room =
            |out: &TopOut, from: f32| out.placed[out.placed.len() - BOTTOM_SHOWN].left() - from;
        let roots_end = with_roots.placed[with_roots.placed.len() - BOTTOM_SHOWN - 1].right();
        assert!(room(&without, LIGHTS_W) > room(&with_roots, roots_end));
    }

    #[test]
    fn roteiro_is_soft_blue_only_while_no_run_order_is_chosen() {
        let mut state = idle();
        assert!(!run_highlight(&state));
        state.run_order = false;
        assert!(run_highlight(&state));
        state.run_order = true;
        state.floating.open_topic(Topic::Event(EventTab::New));
        assert!(run_highlight(&state));
        state.floating.open_topic(Topic::Songs);
        assert!(!run_highlight(&state));
    }

    #[test]
    fn the_bar_fits_in_both_languages() {
        // 800×680 is under 1100 design points and folds. 1280×680 and 960×510 keep the roots.
        for (width, height) in [
            (800.0, 680.0),
            (825.0, 680.0),
            (960.0, 510.0),
            (1280.0, 680.0),
        ] {
            for lang in ["pt-BR", "en"] {
                let harness = Harness::new(width, height, lang);
                let metrics = harness.metrics();
                let out = harness.settle(&idle());
                let folded = width / metrics.scale < MENUS_FOLD_W;
                let menus = if folded { 1 } else { ROOTS.len() };
                assert_eq!(out.placed.len(), menus + BOTTOM_SHOWN);
                // The menus, then the commands in the bottom bar: each row, left to right.
                for (index, pair) in out.placed.windows(2).enumerate() {
                    if index + 1 == menus {
                        continue;
                    }
                    assert!(
                        pair[1].left() + 0.01 >= pair[0].right(),
                        "{lang} {width}x{height}: item {index} {:?} overlaps {:?}",
                        pair[0],
                        pair[1]
                    );
                }
                let last = out.placed.last().expect("shortcuts");
                assert!(
                    last.right() <= width + 0.01,
                    "{lang}: {last:?} leaves the bar"
                );
                // The commands end before Anterior.
                if width >= 1280.0 {
                    let bar = Rect::from_min_max(
                        Pos2::new(metrics.px(COMMANDS_X), 0.0),
                        Pos2::new(width, 1.0),
                    );
                    let previous = step_rects(bar, metrics)[0].left();
                    assert!(
                        last.right() <= previous + 0.01,
                        "{lang} {width}: {last:?} runs under Anterior at {previous}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_shortcut_sends_its_command_and_a_disabled_one_sends_nothing() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");

        // Nothing live: Limpar tudo still clears the show. F2, F3, F4 and Auto are off, and F5 and F6 are not wired.
        let idle_state = idle();
        let out = harness.settle(&idle_state);
        let first = out.placed.len() - SHORTCUT_SHOWN;
        let reset = harness.click(&idle_state, out.placed[first + SHORTCUT_RESET].center());
        assert_eq!(reset.intents, vec![Intent::Reset]);
        for index in (0..SHORTCUT_SHOWN).filter(|&index| index != SHORTCUT_RESET) {
            let clicked = harness.click(&idle_state, out.placed[first + index].center());
            assert!(clicked.intents.is_empty(), "{index}: {:?}", clicked.intents);
        }

        // A song live, everything wired: every button answers with its own intent.
        let mut live = idle();
        live.kind = Kind::Song;
        live.on_output = true;
        live.announcements = 1;
        live.wired = Wired {
            auto: true,
            freeze: true,
            announce: true,
        };
        let out = harness.settle(&live);
        let first = out.placed.len() - SHORTCUT_SHOWN;
        let expected = [
            Intent::HideText,
            Intent::Black,
            Intent::HideBackground,
            Intent::Freeze,
            Intent::StopAnnouncements,
            Intent::Reset,
            Intent::Auto,
        ];
        for (index, intent) in expected.into_iter().enumerate().take(SHORTCUT_SHOWN) {
            let clicked = harness.click(&live, out.placed[first + index].center());
            assert_eq!(clicked.intents, vec![intent], "button {index}");
        }

        // Wired but recording: off again, except Preto.
        let mut recording = live;
        recording.recording = true;
        let out = harness.settle(&recording);
        let first = out.placed.len() - SHORTCUT_SHOWN;
        for index in 0..SHORTCUT_SHOWN {
            let clicked = harness.click(&recording, out.placed[first + index].center());
            if index == SHORTCUT_ALL {
                assert_eq!(clicked.intents, vec![Intent::Black], "recording black");
            } else {
                assert!(clicked.intents.is_empty(), "recording {index}");
            }
        }

        // A video: reset and black. The text and background buttons stay off.
        let mut video = live;
        video.kind = Kind::Video;
        let out = harness.settle(&video);
        let first = out.placed.len() - SHORTCUT_SHOWN;
        let reset = harness.click(&video, out.placed[first + SHORTCUT_RESET].center());
        assert_eq!(reset.intents, vec![Intent::Reset]);
        let black = harness.click(&video, out.placed[first + SHORTCUT_ALL].center());
        assert_eq!(black.intents, vec![Intent::Black]);
        let text = harness.click(&video, out.placed[first + SHORTCUT_TEXT].center());
        assert!(text.intents.is_empty());
    }

    fn key_rects(out: &TopOut) -> Vec<Rect> {
        let first = out.placed.len() - SHORTCUT_SHOWN;
        out.placed[first..].to_vec()
    }

    #[test]
    fn the_bottom_commands_keep_their_rectangles_whatever_is_lit_dimmed_or_relabelled() {
        for (width, height, lang) in [(1280.0, 680.0, "pt-BR"), (960.0, 510.0, "en")] {
            let harness = Harness::new(width, height, lang);
            let still = key_rects(&harness.settle(&idle()));
            assert_eq!(still.len(), SHORTCUT_SHOWN);
            let mut live = idle();
            live.kind = Kind::Song;
            live.wired = Wired {
                auto: true,
                freeze: true,
                announce: true,
            };
            let mut lit = live;
            lit.frozen = true;
            lit.black = true;
            lit.hide_text = true;
            lit.announcements = 2;
            let mut video = live;
            video.kind = Kind::Video;
            for (name, state) in [("live", live), ("lit", lit), ("video", video)] {
                assert_eq!(
                    key_rects(&harness.settle(&state)),
                    still,
                    "{lang} {width}: {name} moved a command"
                );
            }
        }
    }

    #[test]
    fn f5_and_f6_are_lit_only_when_they_do_something() {
        let mut state = idle();
        state.wired = Wired {
            auto: true,
            freeze: true,
            announce: true,
        };
        let lit = |state: &BarState<'_>| {
            let flags = enables(state.kind, state.motion, false, false, state.on_output);
            let specs = shortcut_specs(state, flags);
            (specs[SHORTCUT_FREEZE].enabled, specs[SHORTCUT_ANN].enabled)
        };
        assert_eq!(lit(&state), (false, false), "an empty output");
        state.on_output = true;
        assert_eq!(lit(&state), (true, false), "something on the output");
        state.announcements = 2;
        assert_eq!(lit(&state), (true, true), "announcements on air");
        state.on_output = false;
        state.announcements = 0;
        state.frozen = true;
        assert_eq!(lit(&state), (true, false), "a freeze can always be lifted");

        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        state.frozen = false;
        state.on_output = true;
        let one = harness.settle(&state);
        state.announcements = 2;
        let two = harness.settle(&state);
        assert_eq!(key_rects(&one), key_rects(&two), "the count moved a key");
        let words = harness.shortcut_labels_drawn(&state);
        assert!(
            words.iter().any(|word| word == "Tirar anúncios (2)"),
            "{words:?}"
        );
    }

    #[test]
    fn key_rectangles_stay_put_with_auto_on_and_with_nothing_live() {
        for (width, height) in [(1280.0, 680.0), (825.0, 680.0)] {
            let harness = Harness::new(width, height, "en");
            let off = key_rects(&harness.settle(&idle()));
            let mut running = idle();
            running.kind = Kind::Song;
            running.auto_running = true;
            running.auto_mark = AutoMark::Remaining(0.4);
            let on = key_rects(&harness.settle(&running));
            let mut quiet = idle();
            quiet.title = None;
            quiet.place = None;
            let nothing = key_rects(&harness.settle(&quiet));
            assert_eq!(off, on, "{width}: Auto moved a key");
            assert_eq!(off, nothing, "{width}: an empty output moved a key");
        }
    }

    #[test]
    fn the_longest_english_title_stays_whole_in_the_bar() {
        let harness = Harness::new(1280.0, 680.0, "en");
        let mut state = idle();
        state.kind = Kind::Song;
        state.title = Some("How great is our God");
        state.place = Some((1, 3));
        let out = harness.settle(&state);
        // The status runs to the bar's right edge; the keys are in the bottom bar.
        assert!(out.status.right() <= 1280.0 + 0.01, "{:?}", out.status);
        let painted = harness.texts_in(&state, out.live);
        assert!(
            painted.iter().any(|text| text == "How great is our God"),
            "the fixture title should be whole in {:?}: {painted:?}",
            out.live
        );
        assert!(painted.iter().any(|text| text == "2 / 3"), "{painted:?}");
        // A title wider than that room ellipsizes, and still stops at the bar's edge.
        let long = "How great is our God, and most worthy of praise. ".repeat(8);
        state.title = Some(&long);
        let out = harness.settle(&state);
        assert!(out.status.right() <= 1280.0 + 0.01);
        let painted = harness.texts_in(&state, out.status);
        assert!(
            painted.iter().any(|text| text.contains('…')),
            "no ellipsis in {painted:?} (status {:?})",
            out.status
        );
        assert!(painted.iter().all(|text| !text.contains("city")));
    }

    #[test]
    fn the_live_group_ends_at_the_right_and_never_moves_with_its_title() {
        for (width, height) in [(1280.0, 680.0), (1920.0, 1080.0)] {
            for lang in ["pt-BR", "en"] {
                let harness = Harness::new(width, height, lang);
                let metrics = harness.metrics();
                let mut state = idle();
                state.kind = Kind::Song;
                state.title = Some("Graça");
                state.place = Some((1, 3));
                let short = harness.settle(&state);
                let pad = metrics.space(patmos_kit::space::LG);
                assert!(
                    (short.live.right() - (width - pad)).abs() < 0.5,
                    "{lang} {width}: the group ends at {} not {}",
                    short.live.right(),
                    width - pad
                );
                assert!((short.live.width() - metrics.px(LIVE_W)).abs() < 0.5);
                assert!(
                    short.live.left() >= short.status.left() - 0.01,
                    "{lang} {width}: over the menus"
                );
                let long = "How great is our God, and most worthy of praise. ".repeat(4);
                state.title = Some(&long);
                let long_out = harness.settle(&state);
                assert_eq!(
                    short.live, long_out.live,
                    "the slot does not follow the title"
                );
                let painted = harness.texts_in(&state, long_out.live);
                assert!(painted.iter().any(|text| text.contains('…')), "{painted:?}");
                assert!(painted.iter().any(|text| text == "2 / 3"), "{painted:?}");
                state.title = None;
                state.place = None;
                let idle_out = harness.settle(&state);
                assert_eq!(idle_out.live, Rect::NOTHING);
                assert_eq!(
                    idle_out.status, short.status,
                    "the room does not depend on live"
                );
            }
        }
    }

    #[test]
    fn shortcut_labels_follow_the_clear_flags_without_moving() {
        for lang in ["pt-BR", "en"] {
            let harness = Harness::new(1280.0, 680.0, lang);
            let tr = Tr::new(lang);
            let mut clear = idle();
            clear.kind = Kind::Song;
            let mut hidden = clear;
            hidden.hide_text = true;
            hidden.black = true;
            let clear_out = harness.settle(&clear);
            let hidden_out = harness.settle(&hidden);
            let first = clear_out.placed.len() - SHORTCUT_SHOWN;
            for index in 0..SHORTCUT_SHOWN {
                assert_eq!(
                    clear_out.placed[first + index],
                    hidden_out.placed[first + index],
                    "{lang}: shortcut {index} changed size"
                );
            }
            let clear_labels = harness.shortcut_labels_drawn(&clear);
            let hidden_labels = harness.shortcut_labels_drawn(&hidden);
            let reset = tr.t("shortcut-reset");
            assert_eq!(clear_labels[SHORTCUT_TEXT], tr.t("shortcut-hide-text"));
            assert_eq!(hidden_labels[SHORTCUT_TEXT], tr.t("shortcut-show-text"));
            assert_eq!(clear_labels[SHORTCUT_ALL], tr.t("shortcut-hide-all"));
            assert_eq!(hidden_labels[SHORTCUT_ALL], tr.t("shortcut-show-all"));
            assert_eq!(clear_labels[SHORTCUT_RESET], reset);
            assert_eq!(hidden_labels[SHORTCUT_RESET], reset);
            assert_eq!(
                reset,
                if lang == "pt-BR" {
                    "Limpar tudo"
                } else {
                    "Clear all"
                }
            );
            assert_eq!(SHORTCUT_KEYS, ["F2", "F3", "F4", "F5", "F6", "F8", "A"]);
            let hide_all = harness.settle(&clear);
            let first = hide_all.placed.len() - SHORTCUT_SHOWN;
            let all = hide_all.placed[first + SHORTCUT_ALL];
            let key_at = harness.shortcut_text_at(&clear, all, "F3");
            let word_at = harness.shortcut_text_at(&clear, all, &tr.t("shortcut-hide-all"));
            assert!(
                key_at.x < word_at.x,
                "{lang}: F3 is after the word ({key_at:?} {word_at:?})"
            );
            let reset_rect = hide_all.placed[first + SHORTCUT_RESET];
            let reset_key = harness.shortcut_text_at(&clear, reset_rect, "F8");
            let reset_word = harness.shortcut_text_at(&clear, reset_rect, &reset);
            assert!(
                reset_key.x < reset_word.x,
                "{lang}: F8 is after the word ({reset_key:?} {reset_word:?})"
            );
            for state in [&clear, &hidden] {
                let specs = shortcut_specs(
                    state,
                    enables(state.kind, state.motion, false, false, state.on_output),
                );
                assert!(!specs[SHORTCUT_RESET].on);
                assert!(specs[SHORTCUT_RESET].enabled);
            }
        }
    }

    #[test]
    fn the_auto_button_does_nothing_until_auto_mode_is_wired() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR").with_auto();
        let mut state = idle();
        state.kind = Kind::Song;
        let out = harness.settle(&state);
        let auto = out.placed.last().copied().expect("auto");
        assert!(harness.click(&state, auto.center()).intents.is_empty());
        state.wired.auto = true;
        harness.settle(&state);
        assert_eq!(
            harness.click(&state, auto.center()).intents,
            vec![Intent::Auto]
        );
    }

    #[test]
    fn the_auto_bar_is_on_the_button_while_auto_is_on() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR").with_auto();
        let mut state = idle();
        state.kind = Kind::Song;
        state.auto_running = true;
        state.auto_mark = AutoMark::Remaining(0.5);
        let shown = harness.settle(&state);
        let bar = shown.auto_bar.expect("time left");
        assert_eq!(bar.color, Theme::patmos().accent.base);
        assert!(bar.rect.width() > 10.0, "{}", bar.rect.width());

        state.auto_mark = AutoMark::Waiting;
        let waiting = harness.settle(&state);
        let bar = waiting.auto_bar.expect("waiting");
        assert_eq!(bar.color, Theme::patmos().emphasis);
    }

    /// Opens a root, finds its entries and presses each in a fresh run.
    fn entries_of(root: Pos2, lang: &'static str) -> Vec<Intent> {
        let state = idle();
        let harness = Harness::new(1280.0, 680.0, lang);
        harness.settle(&state);
        harness.click(&state, root);
        let shown = harness.settle(&state);
        assert!(!shown.entries.is_empty(), "no menu opened at {root:?}");
        let mut got = Vec::new();
        for (intent, rect) in shown.entries.clone() {
            let harness = Harness::new(1280.0, 680.0, lang);
            harness.settle(&state);
            harness.click(&state, root);
            harness.settle(&state);
            let pressed = harness.click(&state, rect.center());
            assert_eq!(pressed.intents, vec![intent], "entry {intent:?}");
            got.push(intent);
        }
        got
    }

    #[test]
    fn every_menu_lists_its_entries_and_each_opens_its_panel() {
        for lang in ["pt-BR", "en"] {
            let harness = Harness::new(1280.0, 680.0, lang);
            let placed = harness.settle(&idle()).placed;
            let run = entries_of(placed[0].center(), lang);
            assert_eq!(
                run,
                vec![
                    Intent::OpenTopic(Topic::Event(EventTab::New)),
                    Intent::OpenTopic(Topic::Event(EventTab::Types)),
                ]
            );
            let songs = entries_of(placed[1].center(), lang);
            assert_eq!(
                songs,
                vec![
                    Intent::OpenTopic(Topic::Library),
                    Intent::OpenTopic(Topic::Songs),
                    Intent::OpenTopic(Topic::Slides),
                    Intent::OpenTopic(Topic::Media),
                    Intent::OpenTopic(Topic::Announcements),
                ]
            );
            let settings = entries_of(placed[2].center(), lang);
            assert_eq!(
                settings,
                [
                    Topic::Phone,
                    Topic::Obs,
                    Topic::Sound,
                    Topic::Output,
                    Topic::Language,
                    Topic::Updates,
                    Topic::Backup,
                    Topic::Emet,
                ]
                .map(Intent::OpenTopic)
                .to_vec()
            );
            let view = entries_of(placed[3].center(), lang);
            assert_eq!(
                view,
                vec![
                    Intent::Panel,
                    Intent::LiveMonitor,
                    Intent::Preview,
                    Intent::ToggleProjection,
                ]
            );
            for intent in run.into_iter().chain(songs).chain(settings) {
                let mut floating = Floating::default();
                assert!(intent.open_panel(&mut floating), "{intent:?}");
                assert!(floating.is_open(), "{intent:?} opened nothing");
            }
        }
    }

    #[test]
    fn the_bar_has_four_roots_and_biblioteca_holds_the_four_tabs() {
        for lang in ["pt-BR", "en"] {
            let tr = Tr::new(lang);
            let labels = root_labels(&tr);
            let want: Vec<String> = [
                "menubar-run",
                "menubar-library",
                "menubar-settings",
                "menubar-view",
            ]
            .map(|id| tr.t(id))
            .to_vec();
            assert_eq!(labels.to_vec(), want);
        }
        let mut floating = Floating::default();
        assert!(Intent::OpenTopic(Topic::Announcements).open_panel(&mut floating));
        assert_eq!(floating.topic(), Some(Topic::Announcements));
        assert!(Root::Library.panel_open(floating));
        assert!(!Intent::Black.open_panel(&mut floating));
    }

    #[test]
    fn an_open_menu_is_a_popup_and_esc_closes_it() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        let state = idle();
        let placed = harness.settle(&state).placed;
        assert!(!harness.ctx.any_popup_open());
        harness.click(&state, placed[1].center());
        harness.settle(&state);
        assert!(
            harness.ctx.any_popup_open(),
            "commands stay blocked while a menu is open"
        );
        harness.frame(
            &state,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        harness.settle(&state);
        assert!(!harness.ctx.any_popup_open());
    }

    /// One folded Menu, freshly opened, then the root at `index`.
    fn open_folded(index: usize) -> (Harness, TopOut) {
        let harness = Harness::new(800.0, 680.0, "pt-BR");
        let state = idle();
        let menu = harness.settle(&state).placed[0];
        harness.click(&state, menu.center());
        let open = harness.settle(&state);
        assert_eq!(open.fold_rows.len(), ROOTS.len());
        let clicked = harness.click(&state, open.fold_rows[index].center());
        (harness, clicked)
    }

    #[test]
    fn a_folded_submenu_opens_beside_the_roots_and_an_entry_closes_both() {
        let state = idle();
        let (harness, _) = open_folded(1);
        let open = harness.settle(&state);
        assert_eq!(open.fold_rows.len(), ROOTS.len(), "the roots stay up");
        assert!(!open.entries.is_empty(), "the Songs menu is open");
        let clicked = harness.click(&state, open.entries[0].1.center());
        assert_eq!(clicked.intents, vec![open.entries[0].0]);
        let after = harness.settle(&state);
        assert!(after.fold_rows.is_empty());
        assert!(after.entries.is_empty());
        assert!(!harness.ctx.any_popup_open());
    }

    #[test]
    fn the_folded_menu_opens_the_same_entries() {
        let state = idle();
        let (harness, _) = open_folded(0);
        let run = harness
            .settle(&state)
            .entries
            .iter()
            .map(|(intent, _)| *intent)
            .collect::<Vec<_>>();
        assert_eq!(
            run,
            vec![
                Intent::OpenTopic(Topic::Event(EventTab::New)),
                Intent::OpenTopic(Topic::Event(EventTab::Types)),
            ]
        );
        let (harness, _) = open_folded(1);
        assert_eq!(
            harness
                .settle(&state)
                .entries
                .iter()
                .map(|(intent, _)| *intent)
                .collect::<Vec<_>>(),
            vec![
                Intent::OpenTopic(Topic::Library),
                Intent::OpenTopic(Topic::Songs),
                Intent::OpenTopic(Topic::Slides),
                Intent::OpenTopic(Topic::Media),
                Intent::OpenTopic(Topic::Announcements),
            ]
        );
        let (harness, _) = open_folded(2);
        assert_eq!(
            harness
                .settle(&state)
                .entries
                .iter()
                .map(|(intent, _)| *intent)
                .collect::<Vec<_>>(),
            [
                Topic::Phone,
                Topic::Obs,
                Topic::Sound,
                Topic::Output,
                Topic::Language,
                Topic::Updates,
                Topic::Backup,
                Topic::Emet,
            ]
            .map(Intent::OpenTopic)
            .to_vec()
        );
        let (harness, _) = open_folded(3);
        assert_eq!(
            harness
                .settle(&state)
                .entries
                .iter()
                .map(|(intent, _)| *intent)
                .collect::<Vec<_>>(),
            vec![
                Intent::Panel,
                Intent::LiveMonitor,
                Intent::Preview,
                Intent::ToggleProjection,
            ]
        );
    }

    #[test]
    fn the_settings_menu_sets_the_maintenance_pages_apart_from_atualizacoes() {
        let apart: Vec<&str> = SETTINGS_ENTRIES
            .iter()
            .enumerate()
            .filter(|(index, _)| separator_before(Menu::Settings, *index))
            .map(|(_, entry)| entry.label_id)
            .collect();
        assert_eq!(apart, ["floating-language"]);
    }

    #[test]
    fn the_settings_menu_marks_the_phone_remote_and_warns_about_obs() {
        let tr = Tr::new("pt-BR");
        let quiet = Marks::default();
        assert_eq!(
            settings_labels(&tr, quiet),
            [
                "Celular",
                "OBS",
                "Som",
                "Tela de saída",
                "Idioma",
                "Atualizações",
                "Cópia de segurança",
                "Emet",
            ]
        );
        assert!(
            root_dots(&Theme::patmos(), quiet).is_empty(),
            "a quiet list leaves the root plain"
        );
        assert!(
            settings_entries(quiet)
                .iter()
                .all(|(_, tick)| *tick == Some(false))
        );

        let both = Marks {
            phone: Some(2),
            obs_warning: true,
            ..Marks::default()
        };
        let labels = settings_labels(&tr, both);
        assert_eq!(labels[0], "Celular · ligado, conectados: 2");
        assert_eq!(labels[1], "OBS · sem conexão");
        assert_eq!(labels[2], "Som", "the other entries keep their names");
        assert!(
            root_dots(&Theme::patmos(), both).is_empty(),
            "the phone and the menu words do not light the root; the row's alert does"
        );
        let with_update = Marks {
            update: true,
            ..both
        };
        assert_eq!(
            settings_labels(&tr, with_update)[5],
            "Atualizações · nova versão"
        );
        assert!(root_dots(&Theme::patmos(), with_update).is_empty());
        assert_eq!(
            settings_labels(&tr, both)[5],
            "Atualizações",
            "no mark, no change"
        );
        let entries = settings_entries(both);
        assert_eq!(entries[0].1, Some(true), "the phone entry is ticked");
        assert!(entries[1..].iter().all(|(_, tick)| *tick == Some(false)));
        // Every entry reserves the tick column, so the labels line up.
        assert!(entries.iter().all(|(_, tick)| tick.is_some()));
        let theme = Theme::patmos();
        assert_eq!(
            root_dots(
                &theme,
                Marks {
                    alert: Alert::Look,
                    ..Marks::default()
                }
            ),
            [theme.emphasis],
            "an amber row lights the root amber"
        );
        assert_eq!(
            root_dots(
                &theme,
                Marks {
                    alert: Alert::Broken,
                    phone: Some(1),
                    ..Marks::default()
                }
            ),
            [theme.tones.danger.fill],
            "a red row lights the root red, and a green phone does not"
        );
        assert!(
            root_dots(
                &theme,
                Marks {
                    phone: Some(0),
                    update: true,
                    alert: Alert::None,
                    ..Marks::default()
                }
            )
            .is_empty(),
            "without an amber or red row the root stays plain"
        );
    }

    #[test]
    fn the_settings_root_paints_the_dot_inside_its_button() {
        let harness = Harness::new(1920.0, 680.0, "pt-BR");
        let theme = Theme::patmos();
        let mut marked = idle();
        marked.marks.alert = super::super::settings::Alert::Broken;
        let (settings, dots) = harness.circles_on_settings(&marked);
        assert!(
            dots.contains(&theme.tones.danger.fill),
            "the red dot sits on Configurações {settings:?}"
        );
        let (_, quiet) = harness.circles_on_settings(&idle());
        assert!(quiet.is_empty(), "a quiet list paints no dot");
    }

    fn circles_inside(ctx: &egui::Context, layer: egui::LayerId, rect: Rect) -> Vec<Color32> {
        fn walk(shape: &egui::Shape, rect: Rect, found: &mut Vec<Color32>) {
            match shape {
                egui::Shape::Circle(circle) if rect.contains(circle.center) => {
                    found.push(circle.fill);
                }
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        walk(shape, rect, found);
                    }
                }
                _ => {}
            }
        }
        ctx.graphics(|layers| {
            let mut found = Vec::new();
            if let Some(list) = layers.get(layer) {
                for clipped in list.all_entries() {
                    walk(&clipped.shape, rect, &mut found);
                }
            }
            found
        })
    }

    #[test]
    fn the_close_caption_asks_the_window_to_close() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        let mut state = idle();
        state.captions = true;
        let _ = harness.settle(&state);
        let caption = harness.metrics().px(CAPTION_W);
        let at = Pos2::new(
            1280.0 - caption / 2.0,
            harness.metrics().px(PANEL_ROW_H) / 2.0,
        );
        let metrics = harness.metrics();
        let tr = Tr::new(harness.lang);
        let output = harness.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, harness.size)),
                events: vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                let _ = draw_bars(ui, harness.size, metrics, &tr, &state, harness.auto);
            },
        );
        let sent = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .is_some_and(|viewport| {
                viewport
                    .commands
                    .iter()
                    .any(|command| matches!(command, egui::ViewportCommand::Close))
            });
        output.drop_without_applying_deltas();
        assert!(sent, "the close caption sends Close");
    }

    /// 15-ux/63: the bar says the wall is black or frozen, and saying it moves nothing.
    #[test]
    fn black_and_frozen_are_said_on_the_bar_without_moving_the_status() {
        for (lang, black, frozen) in [
            ("pt-BR", "Preto · F3", "Congelado · F5"),
            ("en", "Black · F3", "Frozen · F5"),
        ] {
            for width in [1280.0, 825.0] {
                let harness = Harness::new(width, 680.0, lang);
                let mut state = idle();
                state.kind = Kind::Song;
                state.title = Some("How great is our God");
                state.place = Some((1, 3));
                let plain = harness.settle(&state);
                let before = harness.texts_in(&state, plain.live);
                assert!(!before.iter().any(|text| text == black || text == frozen));
                for (on_black, on_frozen) in [(true, false), (false, true), (true, true)] {
                    state.black = on_black;
                    state.frozen = on_frozen;
                    let out = harness.settle(&state);
                    assert_eq!(out.live, plain.live);
                    let texts = harness.texts_in(&state, out.live);
                    assert_eq!(
                        texts.iter().any(|text| text == black),
                        on_black,
                        "{texts:?}"
                    );
                    assert_eq!(
                        texts.iter().any(|text| text == frozen),
                        on_frozen,
                        "{texts:?}"
                    );
                    for text in &before {
                        assert!(
                            texts.contains(text),
                            "{width} {lang}: {text} changed: {texts:?}"
                        );
                    }
                }
                state.title = None;
                state.place = None;
                state.frozen = false;
                state.black = true;
                let out = harness.settle(&state);
                let texts = harness.texts_in(&state, out.live);
                assert!(texts.iter().any(|text| text == black), "{texts:?}");
            }
        }
    }
}
