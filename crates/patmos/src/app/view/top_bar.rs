//! Menu bar: root items that open a menu or a floating panel, and the system shortcuts (F1 to
//! F6 and "Auto") at the right. F7 is not one of those buttons: it is "Projeção" in the Ver menu.
//!
//! Widths come from the labels, so pt-BR and English both fit at the design width (a smaller
//! window only scales). A disabled button keeps its place and returns no intent. The Auto
//! button carries the time left, or a warning bar while it waits. Menus are egui popups, so
//! an open menu counts as a popup for the command-key blocking rules and Esc closes it.
//!
//! The view toggles ("Painel", "Ao vivo", "Prévia", "Grafo") live in a "Ver" menu at the end of the
//! root items, because seven labelled shortcuts and the roots leave no room for them in the bar.

use eframe::egui::{self, Align, Align2, Color32, Id, Layout, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics, Theme};

use super::MARK_DOT;
use super::floating::{EventTab, Floating, Sheet, Topic};
use super::settings::Marks;

const MARK_GAP: f32 = 5.0;

/// Width kept free at the left of the bar for the macOS window buttons (three 12 pt buttons,
/// their gaps and a margin).
pub(crate) const LIGHTS_W: f32 = 80.0;

/// One caption button's width, at scale 1 (the Windows 11 proportion).
const CAPTION_W: f32 = 46.0;

/// What is on the output, for which commands can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Nothing,
    Song,
    Deck { interval: bool },
    Video,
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
    pub black: bool,
    pub hide_text: bool,
    pub hide_background: bool,
    pub title: Option<&'a str>,
    pub panel: bool,
    pub live_monitor: bool,
    pub preview: bool,
    /// "Grafo" in Ver. Off leaves the centre song without a graph band.
    pub graph: bool,
    /// "Projeção" in Ver. On while the output window exists. Starts on; not a bar button.
    pub projection: bool,
    /// A run order is chosen. "Roteiro" is soft blue while none is.
    pub run_order: bool,
    /// The output is frozen: F5 reads "Descongelar".
    pub frozen: bool,
    /// An announcement is on air: F6 is yellow.
    pub announcing: bool,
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
    /// F1: back to a freshly opened show. Not a toggle, so the label never changes.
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
    OpenTopic(Topic),
    OpenSheet(Sheet),
    /// "Criar nova música" and "Criar nova versão" open the song editor over the library.
    NewSong,
    NewVersion,
}

impl Intent {
    /// Opens the floating panel this intent names. Returns whether it was one.
    pub(crate) fn open_panel(self, floating: &mut Floating) -> bool {
        match self {
            Self::OpenTopic(topic) => floating.open_topic(topic),
            Self::OpenSheet(sheet) => floating.open_sheet(sheet),
            Self::NewSong | Self::NewVersion => {
                floating.switch_topic_keeping_detail(Topic::Songs);
                floating.open_sheet(Sheet::Song);
            }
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
    /// The logo and the name, before the first menu.
    pub brand: Rect,
    /// "Roteiro", then every other root item, then the shortcuts, left to right. Read by the
    /// headless tests.
    pub placed: Vec<Rect>,
    /// The entries of the menu that is open, with what each asks for. Read by the tests.
    pub entries: Vec<(Intent, Rect)>,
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

/// Enabled only when the command would do something. Recording turns all six off.
pub(crate) fn enables(kind: Kind, motion: Motion, auto_running: bool, recording: bool) -> Enables {
    if recording {
        return Enables {
            previous: false,
            next: false,
            black: false,
            hide_text: false,
            hide_background: false,
            auto: false,
        };
    }
    let (previous, next, black, hide, auto) = match kind {
        Kind::Nothing => (false, false, false, false, auto_running),
        Kind::Song => (motion.previous, motion.next, true, true, true),
        Kind::Deck { interval } => (
            motion.previous,
            motion.next,
            true,
            false,
            auto_running || interval,
        ),
        Kind::Video => (false, false, true, false, false),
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

/// "Clique: vai para o telão" or "Clique: mostra na prévia".
pub(crate) fn click_mode_text(tr: &Tr, preview: bool) -> String {
    tr.t(if preview {
        "click-previews"
    } else {
        "click-goes-live"
    })
}

/// "No ar: <title>", "Nada no ar", or "Preto" when the black form does not fit.
pub(crate) fn on_air_text(
    tr: &Tr,
    title: Option<&str>,
    black: bool,
    max_width: f32,
    width_of: impl Fn(&str) -> f32,
) -> String {
    let Some(title) = title.filter(|title| !title.is_empty()) else {
        return if black {
            tr.t("black-short")
        } else {
            tr.t("nothing-live")
        };
    };
    if !black {
        return tr.t_args("on-air", &[("title", title.to_owned())]);
    }
    let both = tr.t_args("on-air-black", &[("title", title.to_owned())]);
    if width_of(&both) <= max_width {
        both
    } else {
        tr.t("black-short")
    }
}

/// Soft blue "Roteiro" while no run order is chosen, or while one of its pages is open.
fn run_highlight(state: &BarState<'_>) -> bool {
    !state.run_order || matches!(state.floating.topic(), Some(Topic::Event(_)))
}

/// The roots that open a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Menu {
    Run,
    Songs,
    Settings,
    View,
}

/// Every in-window root, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Root {
    Run,
    Songs,
    Slides,
    Media,
    Announce,
    Settings,
    View,
}

const ROOTS: [Root; 7] = [
    Root::Run,
    Root::Songs,
    Root::Slides,
    Root::Media,
    Root::Announce,
    Root::Settings,
    Root::View,
];

impl Root {
    fn label_id(self) -> &'static str {
        match self {
            Self::Run => "menubar-run",
            Self::Songs => "menubar-songs",
            Self::Slides => "menubar-slides",
            Self::Media => "menubar-media",
            Self::Announce => "menubar-announce",
            Self::Settings => "menubar-settings",
            Self::View => "menubar-view",
        }
    }

    fn menu(self) -> Option<Menu> {
        match self {
            Self::Run => Some(Menu::Run),
            Self::Songs => Some(Menu::Songs),
            Self::Settings => Some(Menu::Settings),
            Self::View => Some(Menu::View),
            Self::Slides | Self::Media | Self::Announce => None,
        }
    }

    /// What a root with no menu opens.
    fn opens(self) -> Option<Intent> {
        match self {
            Self::Slides => Some(Intent::OpenTopic(Topic::Slides)),
            Self::Media => Some(Intent::OpenTopic(Topic::Media)),
            Self::Announce => Some(Intent::OpenSheet(Sheet::Announcements)),
            _ => None,
        }
    }

    /// Its panel is open, so it reads as chosen.
    fn panel_open(self, floating: Floating) -> bool {
        match self {
            Self::Run => matches!(floating.topic(), Some(Topic::Event(_))),
            Self::Songs => floating.topic() == Some(Topic::Songs),
            Self::Slides => floating.topic() == Some(Topic::Slides),
            Self::Media => floating.topic() == Some(Topic::Media),
            Self::Announce => floating.sheet() == Some(Sheet::Announcements),
            Self::Settings => matches!(
                floating.topic(),
                Some(
                    Topic::Phone
                        | Topic::Obs
                        | Topic::Sound
                        | Topic::Output
                        | Topic::Diagnostics
                        | Topic::Updates
                        | Topic::Plugins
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

const RUN_ENTRIES: [Entry; 3] = [
    topic("menubar-run-new", Topic::Event(EventTab::New)),
    topic("menubar-run-previous", Topic::Event(EventTab::Open)),
    topic("menubar-run-models", Topic::Event(EventTab::Types)),
];

const SONG_ENTRIES: [Entry; 4] = [
    topic("menubar-songs-library", Topic::Songs),
    command("menubar-songs-new", Intent::NewSong),
    command("menubar-songs-new-version", Intent::NewVersion),
    command("menubar-songs-models", Intent::OpenSheet(Sheet::TextModels)),
];

const SETTINGS_ENTRIES: [Entry; 7] = [
    topic("floating-phone", Topic::Phone),
    topic("floating-obs", Topic::Obs),
    topic("floating-sound", Topic::Sound),
    topic("floating-output", Topic::Output),
    topic("floating-diagnostics", Topic::Diagnostics),
    topic("floating-updates", Topic::Updates),
    topic("floating-plugins", Topic::Plugins),
];

const VIEW_ENTRIES: [Entry; 5] = [
    command("view-panel", Intent::Panel),
    command("view-live", Intent::LiveMonitor),
    command("view-preview", Intent::Preview),
    command("view-graph", Intent::Graph),
    Entry {
        label_id: "view-projection",
        intent: Intent::ToggleProjection,
        key: Some("F7"),
    },
];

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
    let single = |root: Root| MenuDef {
        title_id: root.label_id(),
        items: root
            .opens()
            .map(|intent| MenuItemDef {
                label_id: root.label_id(),
                intent,
                tick: None,
                key: None,
            })
            .into_iter()
            .collect(),
    };
    vec![
        MenuDef {
            title_id: "menubar-run",
            items: defs_of(&RUN_ENTRIES, &[]),
        },
        MenuDef {
            title_id: Root::Songs.label_id(),
            items: defs_of(&SONG_ENTRIES, &[]),
        },
        single(Root::Slides),
        single(Root::Media),
        single(Root::Announce),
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
            ),
        },
    ]
}

/// How many shortcut buttons the bar draws: F1 through F6, then Auto.
const SHORTCUT_COUNT: usize = 7;
/// F2. The wider of "Esconder texto" and "Mostrar texto".
const SHORTCUT_TEXT: usize = 1;
/// F3. The wider of "Esconder tudo" and "Mostrar tudo".
const SHORTCUT_ALL: usize = 2;
/// F5. The wider of "Congelar" and "Descongelar".
const SHORTCUT_FREEZE: usize = 4;
/// Auto, the weighted button at the end of the row.
const SHORTCUT_AUTO: usize = 6;

/// The shortcuts, left to right. F2, F3 and F5 also have a second label; the
/// strings here are the ones drawn while the flag is off.
const SHORTCUT_KEYS: [&str; SHORTCUT_COUNT] = ["F1", "F2", "F3", "F4", "F5", "F6", "A"];

fn shortcut_labels(tr: &Tr) -> [String; SHORTCUT_COUNT] {
    [
        tr.t("shortcut-reset"),
        tr.t("shortcut-hide-text"),
        tr.t("shortcut-hide-all"),
        tr.t("shortcut-clear-bg"),
        tr.t("shortcut-freeze"),
        tr.t("shortcut-stop-ann"),
        tr.t("cmd-auto"),
    ]
}

fn root_labels(tr: &Tr) -> [String; 7] {
    ROOTS.map(|root| tr.t(root.label_id()))
}

#[derive(Clone, Copy, Debug)]
struct Widths {
    roots: [f32; 7],
    shortcuts: [f32; SHORTCUT_COUNT],
}

/// Spare width of every button, so a label never sits against its border.
const SLACK: f32 = 1.0;

/// Design-pixel widths. `body` and `small` are label widths at scale 1 in the body and the
/// small font. F2, F3 and F5 take the wider of their two labels, so a flip never changes size.
fn layout_widths(
    body: impl Fn(&str) -> f32,
    small: impl Fn(&str) -> f32,
    roots: &[String; 7],
    shortcuts: &[String; SHORTCUT_COUNT],
    show_text: &str,
    show_all: &str,
    unfreeze: &str,
) -> Widths {
    let mut root_widths = [0.0; 7];
    for (index, label) in roots.iter().enumerate() {
        // Flat roots: no caret column, only horizontal padding.
        root_widths[index] = body(label) + patmos_kit::space::SM * 2.0 + SLACK;
    }
    let mut shortcut_widths = [0.0; SHORTCUT_COUNT];
    for (index, label) in shortcuts.iter().enumerate() {
        let mut text = small(label);
        // The other label of a button that swaps its words. Both are passed in, so the
        // width does not depend on which one is on screen.
        text = match index {
            SHORTCUT_TEXT => text.max(small(show_text)),
            SHORTCUT_ALL => text.max(small(show_all)),
            SHORTCUT_FREEZE => text.max(small(unfreeze)),
            _ => text,
        };
        // Side inset matches the shortcut button (the small step, equal to its corner).
        // No extra pixel: "No ar" needs the design width that pixel would take.
        shortcut_widths[index] = text + patmos_kit::space::XS * 2.0;
    }
    Widths {
        roots: root_widths,
        shortcuts: shortcut_widths,
    }
}

/// Room left for "No ar" at scale 1, between the last root and the first shortcut.
/// A negative number is a bar that overflows.
#[cfg(test)]
fn status_room(window_width: f32, widths: Widths, brand: f32) -> f32 {
    let roots: f32 = widths.roots.iter().sum();
    let shortcuts: f32 = widths.shortcuts.iter().sum();
    // One SM gap after each flat root, and an XXS gap between each shortcut. The right pad
    // is `space::MD`. Roteiro is one of the roots, so the run-order column is not in this sum.
    let root_gaps = patmos_kit::space::SM * ROOTS.len() as f32;
    let shortcut_gaps = patmos_kit::space::XXS * (SHORTCUT_COUNT - 1) as f32;
    window_width - patmos_kit::space::MD - roots - shortcuts - root_gaps - shortcut_gaps - brand
}

/// The video bar's fit test is the other half of the prototype's `bars_fit_at_1366`.
#[cfg(test)]
pub(super) fn status_room_at(ui: &egui::Ui, tr: &Tr, window_width: f32) -> f32 {
    let measure = |text: &str| {
        text_width(
            ui,
            text,
            patmos_kit::regular(patmos_kit::TextRole::Body.size()),
        )
    };
    let small = |text: &str| {
        text_width(
            ui,
            text,
            patmos_kit::regular(patmos_kit::TextRole::Small.size()),
        )
    };
    let brand = text_width(
        ui,
        "Patmos",
        patmos_kit::semibold(patmos_kit::TextRole::Body.size()),
    );
    status_room(
        window_width,
        layout_widths(
            measure,
            small,
            &root_labels(tr),
            &shortcut_labels(tr),
            &tr.t("shortcut-show-text"),
            &tr.t("shortcut-show-all"),
            &tr.t("shortcut-unfreeze"),
        ),
        BRAND_ICON + patmos_kit::space::SM + brand + patmos_kit::space::SM,
    )
}

/// The mark beside the name, at scale 1.
const BRAND_ICON: f32 = 24.0;

/// Smallest status text worth drawing, at scale 1.
const STATUS_MIN: f32 = 48.0;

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
        brand: Rect::ZERO,
        placed: Vec::new(),
        entries: Vec::new(),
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
    child
        .painter()
        .rect_filled(rect, 0, ui.theme().surface.panel);
    if state.window_drag {
        // Under every button: a press on a button never reaches it.
        let ground = child.interact(
            rect,
            Id::unique(("top-bar", "window-drag")),
            egui::Sense::click_and_drag(),
        );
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
    let shortcuts = shortcut_labels(tr);
    let show_text = tr.t("shortcut-show-text");
    let show_all = tr.t("shortcut-show-all");
    let unfreeze = tr.t("shortcut-unfreeze");
    let widths = {
        let body = |text: &str| {
            text_width(
                &child,
                text,
                patmos_kit::regular(patmos_kit::TextRole::Body.size()),
            )
        };
        let small = |text: &str| {
            text_width(
                &child,
                text,
                patmos_kit::regular(patmos_kit::TextRole::Small.size()),
            )
        };
        layout_widths(
            body, small, &roots, &shortcuts, &show_text, &show_all, &unfreeze,
        )
    };
    let height = metrics.px(patmos_kit::size::CONTROL);
    let y = rect.center().y - height * 0.5;
    let gap = metrics.px(patmos_kit::space::SM);
    // Between shortcuts only. The roots keep SM; this row is one step tighter so F1 fits.
    let shortcut_gap = metrics.px(patmos_kit::space::XXS);

    let mut x = rect.left() + metrics.px(state.left_inset);
    let brand = brand_mark(&child, metrics, Pos2::new(x, y));
    out.brand = brand;
    x = brand.right() + gap;
    let mut anchors = [None; 4];
    if !state.native_menu {
        for (index, root) in ROOTS.iter().enumerate() {
            let width = metrics.px(widths.roots[index]);
            let button = Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, height));
            let menu = root.menu();
            let open = menu.is_some_and(|menu| popup_open(&child, menu))
                || root.panel_open(state.floating);
            let on = if *root == Root::Run {
                run_highlight(state) || open
            } else {
                open
            };
            let response = place(&mut child, button, ("top-root", index), |cell| {
                patmos_kit::menu_root(
                    cell,
                    metrics,
                    ("top-root", index),
                    patmos_kit::MenuRoot {
                        label: &roots[index],
                        open,
                        on,
                        caret: false,
                        width: widths.roots[index],
                        height: patmos_kit::size::CONTROL,
                        radius: patmos_kit::radius::MD,
                    },
                )
            });
            if response.intent.is_some() {
                match (menu, root.opens()) {
                    (Some(menu), _) => egui::Popup::toggle_id(child.ctx(), menu_id(menu)),
                    (None, Some(intent)) => out.intents.push(intent),
                    (None, None) => {}
                }
            }
            if let Some(menu) = menu {
                anchors[menu as usize] = Some(anchor_below(response.rect, rect));
            }
            if *root == Root::Settings {
                let radius = metrics.px(MARK_DOT);
                let step = radius * 2.0 + metrics.px(patmos_kit::space::XXS);
                let mut dot_x = response.rect.right() - radius - metrics.px(patmos_kit::space::XXS);
                for color in root_dots(&child.theme(), state.marks).into_iter().rev() {
                    child.painter().circle_filled(
                        Pos2::new(
                            dot_x,
                            response.rect.top() + radius + metrics.px(patmos_kit::space::XXS),
                        ),
                        radius,
                        color,
                    );
                    dot_x -= step;
                }
            }
            out.placed.push(response.rect);
            x += width + gap;
        }
    }

    // The shortcuts, right-aligned.
    let flags = enables(
        state.kind,
        state.motion,
        state.auto_running,
        state.recording,
    );
    let specs = shortcut_specs(state, flags);
    let captions_w = if state.captions {
        metrics.px(CAPTION_W * 2.0 + patmos_kit::space::MD)
    } else {
        0.0
    };
    if state.captions {
        paint_captions(&mut child, rect, metrics);
    }
    let mut shortcut_x = rect.right() - captions_w - metrics.px(patmos_kit::space::MD);
    let mut shortcut_rects = [Rect::NOTHING; SHORTCUT_COUNT];
    for index in (0..SHORTCUT_COUNT).rev() {
        let width = metrics.px(widths.shortcuts[index]);
        shortcut_x -= width;
        shortcut_rects[index] =
            Rect::from_min_size(Pos2::new(shortcut_x, y), Vec2::new(width, height));
        shortcut_x -= shortcut_gap;
    }
    let status = Rect::from_min_max(
        Pos2::new(x, rect.top()),
        Pos2::new(shortcut_x + shortcut_gap, rect.bottom()),
    );
    if status.width() >= metrics.px(STATUS_MIN) {
        let font = patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Body.size()));
        let text = {
            let measure = |sample: &str| text_width(&child, sample, font.clone());
            on_air_text(tr, state.title, state.black, status.width(), measure)
        };
        let color = if state.black {
            ui.theme().emphasis
        } else {
            ui.theme().text.soft
        };
        patmos_kit::paint_text(&child, status, &text, font, color, Align2::CENTER_CENTER);
    }
    let mut auto_button = None;
    for (index, spec) in specs.iter().enumerate() {
        let label = match index {
            SHORTCUT_TEXT if state.hide_text => show_text.as_str(),
            SHORTCUT_ALL if state.black => show_all.as_str(),
            SHORTCUT_FREEZE if state.frozen => unfreeze.as_str(),
            _ => shortcuts[index].as_str(),
        };
        let response = place(
            &mut child,
            shortcut_rects[index],
            ("top-key", index),
            |cell| {
                patmos_kit::shortcut_button(
                    cell,
                    metrics,
                    ("top-key", index),
                    patmos_kit::ShortcutButton {
                        key: SHORTCUT_KEYS[index],
                        label,
                        on: spec.on,
                        enabled: spec.enabled,
                        warm: spec.warm,
                        width: widths.shortcuts[index],
                        strong: index == SHORTCUT_AUTO,
                    },
                )
            },
        );
        if spec.enabled && response.intent.is_some() {
            out.intents.push(spec.intent);
        }
        if index == SHORTCUT_AUTO {
            auto_button = Some(response.rect);
        }
        out.placed.push(response.rect);
    }

    // Menus. Each is a popup under its root.
    let plain = |entries: &'static [Entry]| -> Vec<(&'static Entry, Option<bool>)> {
        entries.iter().map(|entry| (entry, None)).collect()
    };
    let labels_of = |entries: &[(&Entry, Option<bool>)]| -> Vec<String> {
        entries
            .iter()
            .map(|(entry, _)| tr.t(entry.label_id))
            .collect()
    };
    if let Some(anchor) = anchors[Menu::Run as usize] {
        let run_entries = plain(&RUN_ENTRIES);
        popup_menu(
            &mut child,
            metrics,
            Menu::Run,
            anchor,
            0.0,
            &run_entries,
            &labels_of(&run_entries),
            &mut out,
        );
    }
    if let Some(anchor) = anchors[Menu::Songs as usize] {
        let entries = plain(&SONG_ENTRIES);
        popup_menu(
            &mut child,
            metrics,
            Menu::Songs,
            anchor,
            0.0,
            &entries,
            &labels_of(&entries),
            &mut out,
        );
    }
    if let Some(anchor) = anchors[Menu::Settings as usize] {
        let entries = settings_entries(state.marks);
        let labels = settings_labels(tr, state.marks);
        popup_menu(
            &mut child,
            metrics,
            Menu::Settings,
            anchor,
            0.0,
            &entries,
            &labels,
            &mut out,
        );
    }
    if let Some(anchor) = anchors[Menu::View as usize] {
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
            .map(|(entry, on)| (entry, Some(on)))
            .collect();
        popup_menu(
            &mut child,
            metrics,
            Menu::View,
            anchor,
            0.0,
            &entries,
            &labels_of(&entries),
            &mut out,
        );
    }

    out.auto_bar = auto_button.and_then(|button| auto_bar(&ui.theme(), button, state.auto_mark));
    if let Some(bar) = out.auto_bar {
        child.painter().rect_filled(bar.rect, 1, bar.color);
    }
    out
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

fn place<R>(
    ui: &mut egui::Ui,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut cell = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    cell.set_clip_rect(rect);
    add(&mut cell)
}

#[derive(Clone, Copy)]
enum Caption {
    Maximise,
    Close,
}

/// Maximise (restore when maximised) and close, flush right and the bar's full height.
/// There is no minimise: minimizing the operator window is the same hole as minimizing the output.
/// They talk to the window directly, like the drag in the bar's background.
fn paint_captions(ui: &mut egui::Ui, bar: Rect, metrics: Metrics) {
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
        Menu::Songs => index == 3,
        Menu::Settings => index == 5,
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
        .enumerate()
        .map(|(index, entry)| match (index, marks) {
            (
                0,
                Marks {
                    phone: Some(seen), ..
                },
            ) => tr.t_args("menubar-phone-on", &[("n", seen.to_string())]),
            (
                1,
                Marks {
                    obs_warning: true, ..
                },
            ) => tr.t("menubar-obs-warning"),
            (5, Marks { update: true, .. }) => tr.t("menubar-updates-new"),
            _ => tr.t(entry.label_id),
        })
        .collect()
}

/// The dots on the Configurações root: blue while the phone remote is on, orange while OBS is
/// switched on and not connected, green while a new version waits. Left to right.
fn root_dots(theme: &Theme, marks: Marks) -> Vec<Color32> {
    let mut dots = Vec::new();
    if marks.phone.is_some() {
        dots.push(theme.accent.base);
    }
    if marks.obs_warning {
        dots.push(theme.black_text);
    }
    if marks.update {
        dots.push(theme.accent.light);
    }
    dots
}

struct Spec {
    on: bool,
    enabled: bool,
    warm: bool,
    intent: Intent,
}

fn shortcut_specs(state: &BarState<'_>, flags: Enables) -> [Spec; SHORTCUT_COUNT] {
    [
        // Never lit: reset is not a toggle. It stays enabled with nothing on the output, so
        // the key always does the same thing. Recording keeps the output where it is.
        Spec {
            on: false,
            enabled: !state.recording,
            warm: false,
            intent: Intent::Reset,
        },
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
            enabled: state.wired.freeze && !state.recording,
            warm: false,
            intent: Intent::Freeze,
        },
        Spec {
            on: state.announcing,
            enabled: state.wired.announce && !state.recording,
            warm: true,
            intent: Intent::StopAnnouncements,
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

/// The logo and the word Patmos. The width follows the name at scale 1, then the window scale.
fn brand_mark(ui: &egui::Ui, metrics: Metrics, origin: Pos2) -> Rect {
    let name_w = text_width(
        ui,
        "Patmos",
        patmos_kit::semibold(patmos_kit::TextRole::Body.size()),
    );
    let icon = metrics.px(BRAND_ICON);
    let gap = metrics.px(patmos_kit::space::SM);
    let width = icon + gap + metrics.px(name_w);
    let height = metrics.px(patmos_kit::size::CONTROL);
    let rect = Rect::from_min_size(origin, Vec2::new(width, height));
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + icon * 0.5, rect.center().y),
        Vec2::splat(icon),
    );
    let texture = brand_texture(ui);
    ui.painter().image(
        texture.id(),
        icon_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(Pos2::new(icon_rect.right() + gap, rect.top()), rect.max),
        "Patmos",
        metrics.strong(patmos_kit::TextRole::Body),
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    rect
}

fn brand_texture(ui: &egui::Ui) -> egui::TextureHandle {
    let id = ui.scope_id().with("patmos-brand");
    let ctx = ui.ctx();
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let image = image::load_from_memory(include_bytes!("../../../assets/icon/patmos-32.png"))
        .expect("assets/icon/patmos-32.png is a PNG");
    let rgba = image.to_rgba8();
    let pixels = egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    );
    let texture = ctx.load_texture("patmos-brand", pixels, egui::TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

fn text_width(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, ui.theme().text.primary)
        .size()
        .x
}

#[cfg(test)]
mod tests {
    const PANEL_ROW_H: f32 = 48.0;
    use super::super::shell::PANEL_MIN;
    use super::super::window_metrics;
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
            black: false,
            hide_text: false,
            hide_background: false,
            title: None,
            panel: true,
            live_monitor: true,
            preview: false,
            graph: false,
            projection: true,
            run_order: true,
            frozen: false,
            announcing: false,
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
        let off = enables(Kind::Nothing, still, false, false);
        assert!(!off.previous && !off.next && !off.black);
        assert!(!off.hide_text && !off.hide_background && !off.auto);

        let running_idle = enables(Kind::Nothing, still, true, false);
        assert!(running_idle.auto);
        assert!(!running_idle.black);

        let song = enables(Kind::Song, moving, false, false);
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
        );
        assert!(!at_start.previous && at_start.next);

        let deck = enables(Kind::Deck { interval: true }, moving, false, false);
        assert!(deck.previous && deck.next && deck.black && deck.auto);
        assert!(!deck.hide_text && !deck.hide_background);

        let deck_fixed = enables(Kind::Deck { interval: false }, moving, false, false);
        assert!(!deck_fixed.auto);
        let deck_stop = enables(Kind::Deck { interval: false }, moving, true, false);
        assert!(deck_stop.auto && !deck_stop.hide_text);

        let video = enables(Kind::Video, moving, true, false);
        assert!(video.black);
        assert!(!video.previous && !video.next && !video.hide_text && !video.auto);

        let recording = enables(Kind::Song, moving, true, true);
        assert!(!recording.previous && !recording.next && !recording.black);
        assert!(!recording.hide_text && !recording.hide_background && !recording.auto);
    }

    #[test]
    fn status_and_click_mode_texts() {
        let pt = Tr::new("pt-BR");
        let en = Tr::new("en");
        let wide = |_: &str| 10.0;
        let narrow = |text: &str| text.chars().count() as f32;

        assert_eq!(click_mode_text(&pt, false), "Clique: vai para o telão");
        assert_eq!(click_mode_text(&pt, true), "Clique: mostra na prévia");
        assert_eq!(click_mode_text(&en, false), "Click: goes to the screen");
        assert_eq!(click_mode_text(&en, true), "Click: shows on the preview");

        assert_eq!(on_air_text(&pt, None, false, 1000.0, wide), "Nada no ar");
        assert_eq!(on_air_text(&en, None, false, 1000.0, wide), "Off air");
        assert_eq!(
            on_air_text(&pt, Some("Graça"), false, 1000.0, wide),
            "No ar: Graça"
        );
        assert_eq!(
            on_air_text(&en, Some("Grace"), false, 1000.0, wide),
            "On air: Grace"
        );
        assert_eq!(
            on_air_text(&pt, Some("Graça"), true, 1000.0, narrow),
            "No ar: Graça · Preto"
        );
        assert_eq!(
            on_air_text(&en, Some("Grace"), true, 1000.0, narrow),
            "On air: Grace · Black"
        );
        assert_eq!(on_air_text(&pt, Some("Graça"), true, 8.0, narrow), "Preto");
        assert_eq!(on_air_text(&en, Some("Grace"), true, 8.0, narrow), "Black");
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
    struct Harness {
        ctx: egui::Context,
        size: Vec2,
        lang: &'static str,
    }

    impl Harness {
        fn new(width: f32, height: f32, lang: &'static str) -> Self {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            Self {
                ctx,
                size: Vec2::new(width, height),
                lang,
            }
        }

        fn metrics(&self) -> Metrics {
            window_metrics(self.size)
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
                        let bar = Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(self.size.x, metrics.px(PANEL_ROW_H)),
                        );
                        out = Some(show(ui, bar, metrics, &tr, state));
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
                        let bar = Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(self.size.x, metrics.px(PANEL_ROW_H)),
                        );
                        let out = show(ui, bar, metrics, &tr, state);
                        let first = if state.native_menu { 0 } else { ROOTS.len() };
                        let layer = ui.layer_id();
                        labels = (0..SHORTCUT_COUNT)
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

    #[test]
    fn roteiro_is_the_first_flat_root_at_every_scale() {
        for (width, height) in [
            (960.0, 510.0),
            (1280.0, 680.0),
            (1600.0, 850.0),
            (1920.0, 1010.0),
            (1100.0, 900.0),
        ] {
            for lang in ["pt-BR", "en"] {
                let harness = Harness::new(width, height, lang);
                let metrics = harness.metrics();
                let tr = Tr::new(lang);
                let out = harness.settle(&idle());
                let body = |text: &str| {
                    let mut got = 0.0_f32;
                    harness
                        .ctx
                        .run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, harness.size)),
                                ..Default::default()
                            },
                            |ui| {
                                got = text_width(
                                    ui,
                                    text,
                                    patmos_kit::regular(
                                        metrics.px(patmos_kit::TextRole::Body.size()),
                                    ),
                                )
                            },
                        )
                        .drop_without_applying_deltas();
                    got / metrics.scale
                };
                let run_label = tr.t("menubar-run");
                let songs_label = tr.t("menubar-songs");
                assert_eq!(
                    run_label,
                    if lang == "pt-BR" {
                        "Roteiro"
                    } else {
                        "Run order"
                    }
                );
                assert_eq!(
                    songs_label,
                    if lang == "pt-BR" { "Músicas" } else { "Songs" }
                );
                assert_eq!(
                    ROOTS.map(|root| root.label_id()),
                    [
                        "menubar-run",
                        "menubar-songs",
                        "menubar-slides",
                        "menubar-media",
                        "menubar-announce",
                        "menubar-settings",
                        "menubar-view",
                    ]
                );
                let expected_w = metrics.px(body(&run_label) + patmos_kit::space::SM * 2.0 + SLACK);
                let column = metrics.px(PANEL_MIN);
                assert!(
                    (out.placed[0].width() - expected_w).abs() < 0.5,
                    "{lang} {width}x{height}: {} is not hugged width {expected_w}",
                    out.placed[0].width()
                );
                assert!(
                    (out.placed[0].width() - column).abs() > 1.0,
                    "{lang} {width}x{height}: Roteiro is still the column ({column})"
                );
                assert_eq!(out.brand.left(), 0.0, "{lang}: the logo starts at the left");
                assert!(
                    out.brand.right() <= out.placed[0].left() + 0.5,
                    "{lang}: Patmos sits before Roteiro"
                );
                assert!(out.placed[0].left() > out.brand.left());
                let control = metrics.px(patmos_kit::size::CONTROL);
                assert!(
                    (out.placed[0].height() - control).abs() < 0.001,
                    "{lang}: Roteiro is not CONTROL tall"
                );
                let bar_h = metrics.px(PANEL_ROW_H);
                assert!(
                    (out.placed[0].top() - (bar_h - control) * 0.5).abs() < 0.01,
                    "{lang}: Roteiro is not centred in the bar"
                );
                for (index, root) in ROOTS.iter().enumerate() {
                    let label = tr.t(root.label_id());
                    let placed = out.placed[index];
                    assert!(
                        (placed.top() - out.placed[0].top()).abs() < 0.001
                            && (placed.height() - control).abs() < 0.001,
                        "{lang}: root {index} is not on the same row"
                    );
                    let room = placed.width() - metrics.px(patmos_kit::space::SM * 2.0);
                    assert!(
                        metrics.px(body(&label)) <= room + 0.5,
                        "{lang} root {index} '{label}' does not fit"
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
    fn the_system_menus_hold_every_entry_the_window_menus_hold() {
        let defs = menu_defs();
        let titles: Vec<_> = defs.iter().map(|def| def.title_id).collect();
        assert_eq!(
            titles,
            [
                "menubar-run",
                "menubar-songs",
                "menubar-slides",
                "menubar-media",
                "menubar-announce",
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
            from(&SONG_ENTRIES),
            from(&SETTINGS_ENTRIES),
            from(&VIEW_ENTRIES),
        ] {
            for intent in entries {
                assert!(intents.contains(&intent), "{intent:?} is not in a menu");
            }
        }
        for root in [Root::Slides, Root::Media, Root::Announce] {
            let opens = root.opens().expect("a root without a menu opens a panel");
            assert!(intents.contains(&opens), "{opens:?} is not in a menu");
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
            ]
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
            assert_eq!(
                out.placed.len(),
                SHORTCUT_COUNT,
                "{lang}: only the shortcuts"
            );
            let first = out
                .placed
                .iter()
                .map(|rect| rect.left())
                .fold(f32::MAX, f32::min);
            assert!(first > LIGHTS_W, "{lang}: a shortcut starts at {first}");
            // The shortcuts keep their place, at the right.
            let last = out.placed.last().expect("auto");
            assert!((1280.0 - patmos_kit::space::MD - last.right()).abs() < 0.001);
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
            let last = out.placed.last().expect("auto");
            let button = harness.metrics().px(CAPTION_W);
            // Two caption buttons: maximise and close. A third would be minimise.
            let captions_left = width - button * 2.0;
            assert!(
                last.right() < captions_left,
                "{lang}: Auto ends at {} over the window buttons at {captions_left}",
                last.right()
            );
            assert!(
                last.right() > captions_left - button,
                "{lang}: Auto ends at {} leaving a whole caption button empty before {captions_left}",
                last.right()
            );
            assert_eq!(out.placed.len(), ROOTS.len() + SHORTCUT_COUNT);
            let first_shortcut = out.placed[out.placed.len() - SHORTCUT_COUNT].left();
            let last_root = out.placed[out.placed.len() - SHORTCUT_COUNT - 1].right();
            assert!(
                last_root < first_shortcut,
                "{lang}: the bar is crowded at {width}: roots end {last_root}, shortcuts start {first_shortcut}"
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
            |out: &TopOut, from: f32| out.placed[out.placed.len() - SHORTCUT_COUNT].left() - from;
        let roots_end = with_roots.placed[with_roots.placed.len() - SHORTCUT_COUNT - 1].right();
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
        // 960x510 is scale 0.75 and 1280x680 is scale 1: the same design width.
        for (width, height) in [(960.0, 510.0), (1280.0, 680.0)] {
            for lang in ["pt-BR", "en"] {
                let harness = Harness::new(width, height, lang);
                let metrics = harness.metrics();
                let out = harness.settle(&idle());
                let tr = Tr::new(lang);
                assert_eq!(out.placed.len(), ROOTS.len() + SHORTCUT_COUNT);
                for (index, pair) in out.placed.windows(2).enumerate() {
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

                let measure = |text: &str, size: f32| {
                    let mut got = 0.0;
                    harness
                        .ctx
                        .run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, harness.size)),
                                ..Default::default()
                            },
                            |ui| got = text_width(ui, text, patmos_kit::regular(metrics.px(size))),
                        )
                        .drop_without_applying_deltas();
                    got
                };
                let roots = root_labels(&tr);
                for (index, label) in roots.iter().enumerate() {
                    let rect = out.placed[index];
                    let room = rect.width() - metrics.px(patmos_kit::space::SM * 2.0);
                    assert!(
                        measure(label, patmos_kit::TextRole::Body.size()) <= room + 0.5,
                        "{lang} '{label}' does not fit its button"
                    );
                }
                let labels = shortcut_labels(&tr);
                for (index, label) in labels.iter().enumerate() {
                    let rect = out.placed[ROOTS.len() + index];
                    let room = rect.width() - metrics.px(patmos_kit::space::XS * 2.0);
                    assert!(
                        measure(label, patmos_kit::TextRole::Small.size()) <= room + 0.5,
                        "{lang} '{label}' does not fit its button"
                    );
                }
                let room_for = |index: usize, label: &str| {
                    let rect = out.placed[ROOTS.len() + index];
                    let room = rect.width() - metrics.px(patmos_kit::space::XS * 2.0);
                    assert!(
                        measure(label, patmos_kit::TextRole::Small.size()) <= room + 0.5,
                        "{lang} '{label}' does not fit its button"
                    );
                };
                room_for(SHORTCUT_TEXT, &tr.t("shortcut-show-text"));
                room_for(SHORTCUT_ALL, &tr.t("shortcut-show-all"));
                room_for(SHORTCUT_FREEZE, &tr.t("shortcut-unfreeze"));
            }
        }
    }

    #[test]
    fn every_shortcut_sends_its_command_and_a_disabled_one_sends_nothing() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        let first = ROOTS.len();

        // Nothing live: F1 still resets. F2, F3, F4 and Auto are off, and F5 and F6 are not wired.
        let idle_state = idle();
        let out = harness.settle(&idle_state);
        let reset = harness.click(&idle_state, out.placed[first].center());
        assert_eq!(reset.intents, vec![Intent::Reset]);
        for index in 1..SHORTCUT_COUNT {
            let clicked = harness.click(&idle_state, out.placed[first + index].center());
            assert!(clicked.intents.is_empty(), "{index}: {:?}", clicked.intents);
        }

        // A song live, everything wired: every button answers with its own intent.
        let mut live = idle();
        live.kind = Kind::Song;
        live.wired = Wired {
            auto: true,
            freeze: true,
            announce: true,
        };
        let out = harness.settle(&live);
        let expected = [
            Intent::Reset,
            Intent::HideText,
            Intent::Black,
            Intent::HideBackground,
            Intent::Freeze,
            Intent::StopAnnouncements,
            Intent::Auto,
        ];
        for (index, intent) in expected.into_iter().enumerate() {
            let clicked = harness.click(&live, out.placed[first + index].center());
            assert_eq!(clicked.intents, vec![intent], "button {index}");
        }

        // Wired but recording: off again.
        let mut recording = live;
        recording.recording = true;
        let out = harness.settle(&recording);
        for index in 0..SHORTCUT_COUNT {
            let clicked = harness.click(&recording, out.placed[first + index].center());
            assert!(clicked.intents.is_empty(), "recording {index}");
        }

        // A video: reset and black. The text and background buttons stay off.
        let mut video = live;
        video.kind = Kind::Video;
        let out = harness.settle(&video);
        let reset = harness.click(&video, out.placed[first].center());
        assert_eq!(reset.intents, vec![Intent::Reset]);
        let black = harness.click(&video, out.placed[first + SHORTCUT_ALL].center());
        assert_eq!(black.intents, vec![Intent::Black]);
        let text = harness.click(&video, out.placed[first + SHORTCUT_TEXT].center());
        assert!(text.intents.is_empty());
    }

    #[test]
    fn shortcut_widths_take_the_wider_of_the_two_labels() {
        let small = |text: &str| match text {
            "hide-text" => 10.0,
            "show-text" => 40.0,
            "hide-all" => 50.0,
            "show-all" => 15.0,
            "freeze" => 8.0,
            "unfreeze" => 30.0,
            other => other.len() as f32,
        };
        let roots = ["a", "b", "c", "d", "e", "f", "g"].map(ToOwned::to_owned);
        let resting = [
            "reset".to_owned(),
            "hide-text".to_owned(),
            "hide-all".to_owned(),
            "bg".to_owned(),
            "freeze".to_owned(),
            "ann".to_owned(),
            "auto".to_owned(),
        ];
        let widths = layout_widths(
            |_| 0.0,
            small,
            &roots,
            &resting,
            "show-text",
            "show-all",
            "unfreeze",
        );
        let pad = patmos_kit::space::XS * 2.0;
        assert_eq!(widths.shortcuts[SHORTCUT_TEXT], 40.0 + pad);
        assert_eq!(widths.shortcuts[SHORTCUT_ALL], 50.0 + pad);
        assert_eq!(widths.shortcuts[SHORTCUT_FREEZE], 30.0 + pad);
        // The array holds whichever label is passed as the resting one. The width is the max
        // of the pair, so swapping them (what a flag flip does at draw time) changes nothing.
        let flipped = [
            "reset".to_owned(),
            "show-text".to_owned(),
            "show-all".to_owned(),
            "bg".to_owned(),
            "unfreeze".to_owned(),
            "ann".to_owned(),
            "auto".to_owned(),
        ];
        let swapped = layout_widths(
            |_| 0.0,
            small,
            &roots,
            &flipped,
            "hide-text",
            "hide-all",
            "freeze",
        );
        assert_eq!(
            swapped.shortcuts[SHORTCUT_TEXT],
            widths.shortcuts[SHORTCUT_TEXT]
        );
        assert_eq!(
            swapped.shortcuts[SHORTCUT_ALL],
            widths.shortcuts[SHORTCUT_ALL]
        );
        assert_eq!(
            swapped.shortcuts[SHORTCUT_FREEZE],
            widths.shortcuts[SHORTCUT_FREEZE]
        );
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
            let first = ROOTS.len();
            for index in 0..SHORTCUT_COUNT {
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
            assert_eq!(clear_labels[0], reset);
            assert_eq!(hidden_labels[0], reset);
            for state in [&clear, &hidden] {
                let specs = shortcut_specs(state, enables(state.kind, state.motion, false, false));
                assert!(!specs[0].on);
                assert!(specs[0].enabled);
            }
        }
    }

    #[test]
    fn the_auto_button_does_nothing_until_auto_mode_is_wired() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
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
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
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
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        let placed = harness.settle(&idle()).placed;
        for lang in ["pt-BR", "en"] {
            let run = entries_of(placed[0].center(), lang);
            assert_eq!(
                run,
                vec![
                    Intent::OpenTopic(Topic::Event(EventTab::New)),
                    Intent::OpenTopic(Topic::Event(EventTab::Open)),
                    Intent::OpenTopic(Topic::Event(EventTab::Types)),
                ]
            );
            let songs = entries_of(placed[1].center(), lang);
            assert_eq!(
                songs,
                vec![
                    Intent::OpenTopic(Topic::Songs),
                    Intent::NewSong,
                    Intent::NewVersion,
                    Intent::OpenSheet(Sheet::TextModels),
                ]
            );
            let settings = entries_of(placed[5].center(), lang);
            assert_eq!(
                settings,
                [
                    Topic::Phone,
                    Topic::Obs,
                    Topic::Sound,
                    Topic::Output,
                    Topic::Diagnostics,
                    Topic::Updates,
                    Topic::Plugins,
                ]
                .map(Intent::OpenTopic)
                .to_vec()
            );
            let view = entries_of(placed[6].center(), lang);
            assert_eq!(
                view,
                vec![
                    Intent::Panel,
                    Intent::LiveMonitor,
                    Intent::Preview,
                    Intent::Graph,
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
    fn slides_media_and_announcements_open_their_panel_straight_away() {
        let harness = Harness::new(1280.0, 680.0, "pt-BR");
        let state = idle();
        let placed = harness.settle(&state).placed;
        for (index, topic) in [(2, Topic::Slides), (3, Topic::Media)] {
            let clicked = harness.click(&state, placed[index].center());
            assert_eq!(clicked.intents, vec![Intent::OpenTopic(topic)]);
        }
        let clicked = harness.click(&state, placed[4].center());
        assert_eq!(
            clicked.intents,
            vec![Intent::OpenSheet(Sheet::Announcements)]
        );
        let mut floating = Floating::default();
        assert!(Intent::OpenSheet(Sheet::Announcements).open_panel(&mut floating));
        assert_eq!(floating.sheet(), Some(Sheet::Announcements));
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
                "Diagnóstico",
                "Atualizações",
                "Plugins"
            ]
        );
        assert!(root_dots(&Theme::patmos(), quiet).is_empty());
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
        assert_eq!(labels[0], "Celular · ligado, 2 vistos");
        assert_eq!(labels[1], "OBS · sem conexão");
        assert_eq!(labels[2], "Som", "the other entries keep their names");
        assert_eq!(
            root_dots(&Theme::patmos(), both),
            [Theme::patmos().accent.base, Theme::patmos().black_text]
        );
        let with_update = Marks {
            update: true,
            ..both
        };
        assert_eq!(
            settings_labels(&tr, with_update)[5],
            "Atualizações · nova versão"
        );
        assert_eq!(
            root_dots(&Theme::patmos(), with_update),
            [
                Theme::patmos().accent.base,
                Theme::patmos().black_text,
                Theme::patmos().accent.light
            ]
        );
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
        assert_eq!(
            root_dots(
                &Theme::patmos(),
                Marks {
                    phone: Some(0),
                    obs_warning: false,
                    ..Marks::default()
                }
            ),
            [Theme::patmos().accent.base],
            "a remote on with no phone seen is still marked"
        );
        assert_eq!(
            root_dots(
                &Theme::patmos(),
                Marks {
                    phone: None,
                    obs_warning: true,
                    ..Marks::default()
                }
            ),
            [Theme::patmos().black_text]
        );
    }
}
