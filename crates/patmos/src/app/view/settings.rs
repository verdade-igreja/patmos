//! The Configurações page: a compact Mac-style sidebar on the left and the open topic on the right.
//!
//! Every settings topic is this one page. The list's dots are plain data ([`Nav`]);
//! the body takes [`Page`] and returns [`Intent`]s. The view never reads the application.
//! Statuses stay as dots, never a pairing code or a token (see [`phone_status`]).

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics, TextRole, radius, size, space};

/// The sidebar, in design points. Mac System Settings is about this wide.
pub(crate) const SIDEBAR_W: f32 = 220.0;
/// One sidebar row. Fixed, whatever the status.
const ROW_H: f32 = size::CONTROL;
/// The room kept at a row's right end for the word of one that needs a look.
const ROW_WORD_W: f32 = 92.0;
/// The sidebar's right edge, and the hairlines inside a content card.
const HAIRLINE: f32 = 1.0;
/// The content column never grows past this; leftover room stays empty on the right.
const CONTENT_MAX_W: f32 = 720.0;
/// The page title's band: Title text with a little air, shorter than a control.
const TITLE_H: f32 = 18.0;
/// Gap under a group, before the next caption.
const GROUP_GAP: f32 = space::MD;

const QR_SIZE: f32 = 232.0;
/// "Desconectar" and "Disconnect".
const DISCONNECT_W: f32 = 112.0;
/// The OBS switch with its label, and the row that holds what OBS says beside it.
const OBS_SWITCH_W: f32 = 340.0;
const OBS_STATUS_H: f32 = 36.0;
/// "Letra" and "Mídia", before their addresses.
const OBS_NAME_W: f32 = 56.0;
/// A drawn screen, at most this wide.
const SCREEN_MAX_W: f32 = 190.0;
/// Gap between two screens.
const SCREEN_GAP: f32 = space::LG;
/// Face height over width: 16:10.
const FACE_H: f32 = 10.0 / 16.0;
/// The little stand under a face.
const STAND_W: f32 = 28.0;
const STAND_H: f32 = 6.0;
const NECK_H: f32 = 8.0;
/// The chosen screen's outline.
const SCREEN_STROKE: f32 = 2.0;
/// The lyric-fade number, beside the slider.
const LYRIC_FIELD_W: f32 = 76.0;
/// The slider's top. The field still accepts up to 2000.
const LYRIC_SLIDER_MAX: f32 = 600.0;
/// Room for "Troca da letra" and "Lyrics change".
const LYRIC_LABEL_W: f32 = 120.0;
/// Room a card's inner layout may use before the parent reserves the measured height.
const CARD_ROOM: f32 = 2400.0;

/// What one page shows. Only the page of the open topic is built.
pub(crate) enum Page {
    Phone(PhoneIn),
    Obs(ObsIn),
    Sound(SoundIn),
    Output(OutputIn),
    Language(LanguageIn),
    Updates(UpdatesIn),
    Backup(BackupIn),
    Plugins(Box<PluginsIn>),
    Emet(EmetIn),
    /// Part 11's draft page, drawn by `settings_design` for the design screen.
    #[cfg(feature = "design")]
    Draft(super::settings_design::Draft),
}

/// Where a video export of the draft stands. The page turns this into a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExportNote {
    /// This computer has no ffmpeg: "Exportar vídeo…" is dimmed and the line says why.
    Unavailable,
    Idle,
    Running(u32),
    Done,
    Failed(&'static str),
}

pub(crate) use super::fundo::PluginsIn;

pub(crate) struct PairedPhone {
    pub id: i64,
    pub name: String,
    /// "há 3 min", "nunca conectou".
    pub seen: String,
}

pub(crate) struct PhoneIn {
    pub on: bool,
    pub status: String,
    /// The address a phone opens, with the single-use code in it. Only the page shows it.
    pub pairing_url: Option<String>,
    pub qr: Option<egui::TextureHandle>,
    pub addresses: Vec<String>,
    pub chosen: Option<usize>,
    /// Said instead of the address list when the machine has no private IPv4.
    pub no_address: Option<String>,
    /// "Não funcionou?" is open.
    pub help: bool,
    /// "Celular do louvor entrou.", for a while after a pairing.
    pub joined: Option<String>,
    pub paired: Vec<PairedPhone>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    Neutral,
    Good,
    Warning,
}

pub(crate) struct LinkPage {
    pub label: String,
    /// On the address Patmos picked.
    pub url: String,
    /// The same page on the computer's other addresses.
    pub others: Vec<String>,
}

pub(crate) struct ObsLinks {
    /// The browser-source links need the phone remote's server.
    pub remote_on: bool,
    pub has_link: bool,
    /// Empty until this session generated the link (only the hash is stored).
    pub pages: Vec<LinkPage>,
    /// A link exists, but its token is not in this session.
    pub keep_note: bool,
    pub no_address: Option<String>,
    /// "Outro endereço" is open.
    pub other: bool,
}

pub(crate) struct ObsIn {
    pub on: bool,
    pub host: String,
    pub port: String,
    pub password: String,
    pub status: String,
    pub tone: Tone,
    pub missing_input: Option<String>,
    pub media_input: String,
    pub scenes: Vec<String>,
    pub scene_during: String,
    pub scene_after: String,
    pub can_test: bool,
    pub links: ObsLinks,
}

pub(crate) struct DeviceChoice {
    /// mpv device name. `None` is the system default.
    pub name: Option<String>,
    pub label: String,
}

pub(crate) struct LanguageIn {
    /// Index into [`LANGUAGES`] of the choice kept for the next start.
    pub selected: usize,
    /// The choice differs from the language on screen.
    pub restart: bool,
}

/// The languages, each with its own name for itself.
pub(crate) const LANGUAGES: [(&str, &str); 2] = [("pt-BR", "Português"), ("en", "English")];

pub(crate) struct SoundIn {
    pub devices: Vec<DeviceChoice>,
    pub selected: Option<usize>,
    pub loading: bool,
    /// 0 to 1.
    pub volume: f32,
    pub percent: u8,
    pub muted: bool,
    /// "Testar som" can play now: no video is on air, and the sound is not muted.
    pub test: bool,
}

/// One screen drawn on the Telas page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OutputScreen {
    pub name: String,
    pub width: u32,
    pub height: u32,
}

pub(crate) struct OutputIn {
    /// `--windowed`: the output window is moved by hand, so there is no monitor to choose.
    /// The lyric fade stays editable.
    pub windowed: bool,
    pub monitor: usize,
    /// Milliseconds of one lyric-fade leg.
    pub lyric_fade_ms: u32,
    /// The lyric change fades. Off: it cuts, and the milliseconds are greyed.
    pub lyric_smooth: bool,
    pub screens: Vec<OutputScreen>,
    /// The test pattern is on the output.
    pub test_on: bool,
    /// The output window is open, so the test pattern can be shown.
    pub output_open: bool,
    /// "Só no Programa" is chosen: no screen is.
    pub program_only: bool,
    /// A start puts back on the output what was live at close.
    pub resume_live: bool,
}

/// Why a check or a download failed, without any technical detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UpdateProblem {
    /// GitHub has no published release to find.
    NotFound,
    Network,
    Malformed,
    /// The release has no installer.
    Missing,
    /// The download did not match its checksum and was thrown away.
    Hash,
    Disk,
    /// The installer would not start.
    Install,
}

/// Where the update stands. One state at a time, from the first check to the install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Failed(UpdateProblem),
    /// A newer version exists. `installable` is false on systems with no installer, and for a
    /// release that has none: the page then offers the release link.
    Available {
        version: String,
        notes: String,
        installable: bool,
    },
    /// Install was pressed while something is live: ask before closing Patmos.
    Confirming {
        version: String,
    },
    /// `percent` is `None` while the size is not known.
    Downloading {
        percent: Option<u8>,
    },
    /// Downloaded and verified, waiting because something is live.
    Ready,
}

pub(crate) struct BackupIn {
    /// When the last copy was made.
    pub last: Option<String>,
    pub note: Option<BackupNote>,
}

/// How the last thing asked of the page ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BackupNote {
    /// The file written.
    Saved(String),
    /// A copy is staged: it takes the library's place at the next start.
    Ready,
    /// Restoring is refused while something is on air.
    Live,
    Damaged,
    Newer,
    Failed,
}

pub(crate) struct UpdatesIn {
    pub current: String,
    pub state: UpdateState,
    /// "Procurar atualizações ao abrir".
    pub check_on_open: bool,
    /// A log file exists to reveal.
    pub has_log: bool,
}

pub(crate) use super::emet::EmetIn;

/// "Criar a partir deste" on the library's fundo page.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(crate) enum Make {
    Image,
    Video,
    Variation,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// "Desfazer" beside "Voltar", or Ctrl/Cmd+Z: the last switch or choice goes back.
    SettingsUndo,
    UpdatesCheck,
    UpdatesInstall,
    UpdatesConfirm,
    UpdatesCancel,
    UpdatesInstallNow,
    UpdatesOpenPage,
    UpdatesCheckOnOpen(bool),
    BackupSave,
    BackupRestore,
    PhoneSwitch(bool),
    /// Opens or closes "Não funcionou?".
    PhoneHelp,
    PhoneAddress(usize),
    PhoneRevoke(i64),
    ObsSwitch(bool),
    ObsHost(String),
    ObsPort(String),
    ObsPassword(String),
    ObsMediaInput(String),
    /// A text field was left or Enter was pressed: save what was typed.
    ObsCommit,
    ObsSceneDuring(String),
    ObsSceneAfter(String),
    ObsTest,
    ObsLink,
    ObsRemoteOn,
    /// Opens or closes "Outro endereço".
    ObsOtherAddress,
    Copy(String),
    SoundDevice(Option<String>),
    SoundVolume(f32),
    SoundMute(bool),
    /// "Testar som".
    SoundTest,
    /// Index into [`LANGUAGES`].
    Language(usize),
    OutputMonitor(usize),
    OutputProgramOnly,
    /// Show the test pattern, or take it off.
    OutputTest(bool),
    /// The typed lyric-fade leg. Applied when it is a whole number of milliseconds from 0 to 2000.
    LyricFade(String),
    /// The slider's lyric-fade leg, 0 to 600.
    LyricFadeMs(u32),
    /// Fade the lyric change, or cut it.
    LyricSmooth(bool),
    /// Put back on the output, at the next start, what was live at close.
    ResumeLive(bool),
    /// Show the log file in Finder or Explorer.
    RevealLog,
    BackdropOff,
    BackdropFilter(usize),
    BackdropNew,
    /// One click on a tile: select it and put it live.
    BackdropTile(u64),
    BackdropSwatch(crate::backdrop::Slot, usize),
    BackdropOther(crate::backdrop::Slot),
    BackdropOtherText(String),
    BackdropOtherAnswer(bool),
    /// One click on a colour scheme: the four colours, nothing else.
    BackdropScheme(usize),
    /// The editor picker set a colour. The draft changes; the projector does not.
    BackdropPickerColor(String),
    BackdropPickerText(String),
    BackdropPickerClose,
    /// A row of the list: open that topic.
    Open(super::floating::Topic),
    /// The quick panel's "Usar agora".
    BackdropUse,
    /// The editor on the draft (`None`, "Todos os ajustes…") or on a look ("Editar…").
    BackdropEdit(Option<u64>),
    BackdropBack,
    BackdropFavorite(u64),
    /// Export a look, or the draft: opens the options card.
    BackdropExport(Option<u64>),
    BackdropExportSize(usize),
    BackdropExportFps(usize),
    BackdropExportFormat(usize),
    BackdropExportGo,
    BackdropExportCancel,
    BackdropDelete(u64),
    BackdropDeleteAnswer(bool),
    /// Movement `index` (0 is the base) shows scene `scene`.
    BackdropMovement {
        index: usize,
        scene: usize,
    },
    /// "Adicionar movimento": one more over the others, up to three.
    BackdropAddMovement,
    /// Removes an added movement; the first one always stays.
    BackdropRemoveMovement(usize),
    /// Camadas: the sliders adjust this movement. The draft does not change.
    BackdropChooseMovement(usize),
    BackdropLayerAmount(f32),
    BackdropLayerZoom(f32),
    BackdropLayerSeed(f32),
    BackdropLayerHue(f32),
    BackdropLayerSat(f32),
    BackdropLayerSpeed(f32),
    BackdropBrightness(f32),
    /// Seconds of one cycle.
    BackdropSpeed(f32),
    BackdropVignette(f32),
    BackdropGrain(f32),
    BackdropTab(usize),
    BackdropLyrics(bool),
    /// The BPM field as typed. Applied on [`Self::BackdropBpmCommit`].
    BackdropBpm(String),
    BackdropBpmCommit,
    /// Beats per cycle as typed. Applied on [`Self::BackdropBeatsCommit`].
    BackdropBeats(String),
    BackdropBeatsCommit,
    BackdropTap,
    /// "Modelos…": the ready looks replace the editor body. A typed BPM is cleared.
    BackdropModelos,
    /// Back from Modelos to the editor, the draft untouched.
    BackdropModelosBack,
    /// Search in Modelos.
    BackdropModelosSearch(String),
    /// "Manter minhas cores".
    BackdropKeepColours(bool),
    /// Visible Modelos tiles this frame, as indices into the ready looks.
    BackdropModelosVisible(Vec<usize>),
    /// A click on a ready look: apply it to the draft.
    BackdropApplyModelo(usize),
    /// "Sortear": a random look in the draft.
    BackdropSortear,
    /// What "Sortear" keeps: 0 movement, 1 colours, 2 settings.
    BackdropLock(usize, bool),
    /// Ctrl+Z: the draft from before the last look or the last draw.
    BackdropUndo,
    /// Open or leave the name field in the editor's head.
    BackdropNameEdit(bool),
    /// The name as typed there, not yet kept.
    BackdropNameText(String),
    BackdropName(String),
    BackdropSave,
    /// "Salvar como novo": the draft becomes a new look.
    BackdropSaveNew,
    BackdropEditorUse,
    BackdropMake(Make),
    EmetBase(String),
    /// The key as typed. It stays in memory until Emet accepts it.
    EmetKey(String),
    EmetConnect,
    EmetDisconnect,
}

/// A control the page drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    UpdatesCheck,
    UpdatesInstall,
    UpdatesConfirm,
    UpdatesCancel,
    UpdatesInstallNow,
    UpdatesOpenPage,
    UpdatesCheckOnOpen,
    BackupSave,
    BackupRestore,
    PhoneSwitch,
    PhoneHelp,
    PhoneAddress,
    PhoneRevoke(usize),
    /// The heading over the phones.
    PhonePaired,
    ObsSwitch,
    ObsHost,
    ObsPort,
    ObsPassword,
    ObsMediaInput,
    ObsSceneDuring,
    ObsSceneAfter,
    ObsTest,
    ObsLink,
    ObsRemoteOn,
    ObsOtherAddress,
    ObsCopy(usize),
    SoundDevice,
    SoundVolume,
    SoundMute,
    SoundTest,
    Language,
    /// All the drawn screens.
    OutputScreens,
    /// One drawn screen.
    OutputScreen(usize),
    OutputProgramOnly,
    OutputTest,
    ResumeLive,
    LyricFade,
    LyricSlider,
    LyricSmooth,
    RevealLog,
    BackdropOff,
    BackdropFilter,
    BackdropNew,
    BackdropTile(u64),
    BackdropDots(u64),
    BackdropMenuEdit,
    BackdropMenuFavorite,
    BackdropMenuExport,
    BackdropMenuDelete,
    BackdropDeleteYes,
    BackdropFields,
    BackdropLights,
    BackdropLight2,
    BackdropLight3,
    BackdropScheme(usize),
    BackdropPicker,
    BackdropUse,
    BackdropMore,
    BackdropBack,
    BackdropMovement(usize),
    BackdropMovementRemove(usize),
    BackdropAddMovement,
    BackdropLayerAmount,
    BackdropLayerZoom,
    BackdropLayerSeed,
    BackdropLayerHue,
    BackdropLayerSat,
    BackdropLayerSpeed,
    /// Camadas: the chosen movement's scene list.
    BackdropLayerScene,
    BackdropBrightness,
    BackdropSpeed,
    BackdropVignette,
    BackdropGrain,
    BackdropTabs,
    BackdropPrev,
    BackdropNext,
    BackdropBpm,
    BackdropBeats,
    BackdropTap,
    BackdropLyrics,
    BackdropPreview,
    BackdropModelos,
    BackdropModelosBack,
    BackdropModelosSearch,
    BackdropKeepColours,
    BackdropModelo(usize),
    BackdropUndo,
    BackdropStyle(usize),
    BackdropColourBar,
    BackdropColour(usize),
    BackdropDone,
    BackdropSettings,
    BackdropSortear,
    BackdropLock(usize),
    BackdropNameEdit,
    BackdropNameSave,
    BackdropNameCancel,
    BackdropName,
    BackdropSave,
    BackdropSaveNew,
    BackdropEditorUse,
    BackdropMake(Make),
    BackdropExport,
    BackdropExportSize,
    BackdropExportFps,
    BackdropExportFormat,
    BackdropExportGo,
    BackdropExportCancel,
    EmetBase,
    EmetKey,
    EmetConnect,
    EmetDisconnect,
    /// One row of the grouped list.
    Nav(usize),
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// "Desligado", or "Ligado" with the number of phones connected (seen in the last 6 s).
pub(crate) fn phone_status(tr: &Tr, on: bool, seen: usize) -> String {
    if !on {
        return tr.t("settings-phone-off");
    }
    tr.t_args("settings-phone-on", &[("n", seen.to_string())])
}

/// What the Configurações menu marks: the phone remote (with the phones seen), OBS, a new
/// version, and the worst row of the list (the dot on the menu root).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    /// `Some(phones seen in the last 6 s)` while the remote is on.
    pub phone: Option<usize>,
    /// OBS is switched on and not connected.
    pub obs_warning: bool,
    /// A newer version was found and is not installed yet.
    pub update: bool,
    /// Amber or red when a row needs a look or is broken. The menu root paints one dot.
    pub alert: Alert,
}

/// One row of the Configurações list, in the order the page draws them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    Output,
    Sound,
    Phone,
    Obs,
    Emet,
    Language,
    Updates,
    Backup,
}

impl Row {
    pub(crate) const ALL: [Self; 8] = [
        Self::Output,
        Self::Sound,
        Self::Phone,
        Self::Obs,
        Self::Emet,
        Self::Language,
        Self::Updates,
        Self::Backup,
    ];

    pub(crate) fn index(self) -> usize {
        Self::ALL.iter().position(|row| *row == self).unwrap_or(0)
    }

    pub(crate) fn topic(self) -> super::floating::Topic {
        use super::floating::Topic;
        match self {
            Self::Output => Topic::Output,
            Self::Sound => Topic::Sound,
            Self::Phone => Topic::Phone,
            Self::Obs => Topic::Obs,
            Self::Emet => Topic::Emet,
            Self::Language => Topic::Language,
            Self::Updates => Topic::Updates,
            Self::Backup => Topic::Backup,
        }
    }

    fn label_id(self) -> &'static str {
        match self {
            Self::Output => "settings-row-screens",
            Self::Sound => "floating-sound",
            Self::Phone => "floating-phone",
            Self::Obs => "floating-obs",
            Self::Emet => "floating-emet",
            Self::Language => "floating-language",
            Self::Updates => "floating-updates",
            Self::Backup => "floating-backup",
        }
    }
}

/// The list row for a settings topic. [`super::floating::Topic::Settings`] opens on Telas.
pub(crate) fn row_of(topic: super::floating::Topic) -> Option<Row> {
    use super::floating::Topic;
    Some(match topic {
        Topic::Output | Topic::Settings => Row::Output,
        Topic::Sound => Row::Sound,
        Topic::Phone => Row::Phone,
        Topic::Obs => Row::Obs,
        Topic::Emet => Row::Emet,
        // The fundo animado page has no row: Fundos does what it did.
        Topic::Plugins => Row::Output,
        Topic::Language => Row::Language,
        Topic::Updates => Row::Updates,
        Topic::Backup => Row::Backup,
        _ => return None,
    })
}

/// Amber needs a look, red is broken. A row that is fine or switched off says nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Look,
    Broken,
    Off,
}

/// The worst row: red before amber. A quiet row does not light the menu root.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Alert {
    #[default]
    None,
    Look,
    Broken,
}

/// What one row says at its right end. Only [`Status::Look`] and [`Status::Broken`] are drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RowMark {
    pub word: Option<String>,
    pub status: Status,
}

impl RowMark {
    pub(crate) fn off() -> Self {
        Self {
            word: None,
            status: Status::Off,
        }
    }
}

/// The grouped list: which row is open, and what each row says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Nav {
    pub chosen: Row,
    pub marks: [RowMark; 8],
}

impl Nav {
    pub(crate) fn quiet(chosen: Row) -> Self {
        Self {
            chosen,
            marks: std::array::from_fn(|_| RowMark::off()),
        }
    }

    pub(crate) fn mark(&self, row: Row) -> &RowMark {
        &self.marks[row.index()]
    }

    /// Amber or red, red first. A quiet list leaves the menu root plain.
    pub(crate) fn alert(&self) -> Alert {
        let mut look = false;
        for mark in &self.marks {
            match mark.status {
                Status::Broken => return Alert::Broken,
                Status::Look => look = true,
                Status::Off => {}
            }
        }
        if look { Alert::Look } else { Alert::None }
    }
}

pub(crate) fn status_color(theme: &patmos_kit::Theme, status: Status) -> Color32 {
    match status {
        Status::Look => theme.emphasis,
        Status::Broken => theme.tones.danger.fill,
        Status::Off => theme.text.muted,
    }
}

pub(crate) fn alert_color(theme: &patmos_kit::Theme, alert: Alert) -> Option<Color32> {
    match alert {
        Alert::Look => Some(theme.emphasis),
        Alert::Broken => Some(theme.tones.danger.fill),
        Alert::None => None,
    }
}

const GROUPS: [(&str, &[Row]); 3] = [
    ("settings-group-screens", &[Row::Output, Row::Sound]),
    ("settings-group-links", &[Row::Phone, Row::Obs, Row::Emet]),
    (
        "settings-group-system",
        &[Row::Language, Row::Updates, Row::Backup],
    ),
];

pub(crate) fn tone_color(theme: &patmos_kit::Theme, tone: Tone) -> Color32 {
    match tone {
        Tone::Neutral => theme.text.muted,
        Tone::Good => theme.accent.light,
        Tone::Warning => theme.black_text,
    }
}

/// The sidebar on the left of `rect` and the open topic on the right. A tall body scrolls.
pub(super) fn body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: &Page,
    nav: &Nav,
) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let sidebar_w = metrics.px(SIDEBAR_W).min(rect.width());
    let sidebar = Rect::from_min_size(rect.min, Vec2::new(sidebar_w, rect.height()));
    let rest = Rect::from_min_max(Pos2::new(sidebar.right(), rect.top()), rect.max);
    draw_nav(ui, sidebar, metrics, tr, nav, &mut out);
    if rest.width() <= 0.0 || rest.height() <= 0.0 {
        return out;
    }
    draw_page(ui, rest, metrics, tr, page, nav, &mut out);
    out
}

/// The content rectangle to the right of the sidebar, for tests that measure the topic body.
#[cfg(test)]
pub(crate) fn content_rect(rect: Rect, metrics: Metrics) -> Rect {
    let sidebar_w = metrics.px(SIDEBAR_W).min(rect.width());
    let rest_left = (rect.left() + sidebar_w).min(rect.right());
    Rect::from_min_max(Pos2::new(rest_left, rect.top()), rect.max)
}

/// Group captions and one fixed row each. Only the chosen row's colours change.
fn draw_nav(ui: &mut egui::Ui, list: Rect, metrics: Metrics, tr: &Tr, nav: &Nav, out: &mut Out) {
    let theme = ui.theme();
    ui.painter().rect_filled(list, 0.0, theme.surface.panel);
    let hair = metrics.px(HAIRLINE);
    ui.painter().vline(
        list.right() - hair * 0.5,
        list.y_range(),
        Stroke::new(hair, theme.border.subtle),
    );
    let row_h = metrics.px(ROW_H);
    let cap_h = metrics.px(size::CAPTION_H);
    let pad = metrics.space(space::SM);
    let group_gap = metrics.space(GROUP_GAP);
    let mut y = list.top();
    for (caption_id, rows) in GROUPS {
        y += group_gap;
        let caption = Rect::from_min_size(
            Pos2::new(list.left() + pad, y),
            Vec2::new((list.width() - pad * 2.0).max(0.0), cap_h),
        );
        if caption.bottom() <= list.bottom() {
            let text = tr.t(caption_id);
            patmos_kit::paint_text(
                ui,
                caption,
                &text,
                metrics.font(TextRole::Small),
                theme.text.muted,
                Align2::LEFT_CENTER,
            );
        }
        y += cap_h;
        for row in rows {
            let rect =
                Rect::from_min_size(Pos2::new(list.left(), y), Vec2::new(list.width(), row_h));
            out.controls.push((Control::Nav(row.index()), rect));
            if rect.top() < list.bottom() {
                paint_row(ui, rect, metrics, tr, nav, *row, out);
            }
            y += row_h;
        }
    }
}

fn paint_row(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    nav: &Nav,
    row: Row,
    out: &mut Out,
) {
    let theme = ui.theme();
    let name = tr.t(row.label_id());
    let mark = nav.mark(row);
    let status = match mark.status {
        Status::Off => "",
        Status::Look | Status::Broken => mark.word.as_deref().unwrap_or(""),
    };
    let label = if status.is_empty() {
        name.clone()
    } else {
        format!("{name} {status}")
    };
    let response = ui
        .interact(
            rect,
            ui.scope_id().with(("settings-row", row.index())),
            egui::Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    let chosen = nav.chosen == row;
    let pad = metrics.space(space::SM);
    let fill_rect = rect.shrink2(Vec2::new(pad, 0.0));
    let corner = egui::CornerRadius::same(metrics.radius(radius::SM));
    let hover = ui
        .ctx()
        .animate_bool(response.id.with("hover"), response.hovered() && !chosen);
    let fill = if chosen {
        theme.accent.bg
    } else {
        Color32::TRANSPARENT.lerp_to_gamma(theme.surface.hover, hover)
    };
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(fill_rect, corner, fill);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            fill_rect,
            corner,
            Stroke::new(metrics.px(size::FOCUS_RING), theme.border.focus),
            StrokeKind::Inside,
        );
    }
    let word_rect = Rect::from_min_max(
        Pos2::new(fill_rect.right() - pad - metrics.px(ROW_WORD_W), rect.top()),
        Pos2::new(fill_rect.right() - pad, rect.bottom()),
    );
    // A quiet row gives the word's room to its name.
    let name_right = if status.is_empty() {
        word_rect.right()
    } else {
        word_rect.left() - pad * 0.5
    };
    let name_rect = Rect::from_min_max(
        Pos2::new(fill_rect.left() + pad, rect.top()),
        Pos2::new(name_right, rect.bottom()),
    );
    let font = metrics.font(TextRole::Body);
    let name = patmos_kit::ellipsize(ui, &name, font.clone(), name_rect.width());
    patmos_kit::paint_text(
        ui,
        name_rect,
        &name,
        font,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    if !status.is_empty() {
        let font = metrics.font(TextRole::Small);
        let word = patmos_kit::ellipsize(ui, status, font.clone(), word_rect.width());
        patmos_kit::paint_text(
            ui,
            word_rect,
            &word,
            font,
            status_color(&theme, mark.status),
            Align2::RIGHT_CENTER,
        );
    }
    if response.clicked() {
        out.intents.push(Intent::Open(row.topic()));
    }
}

/// The open topic: its name as a title, then the body. Form pages sit in grouped cards.
fn draw_page(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: &Page,
    nav: &Nav,
    out: &mut Out,
) {
    let pad_x = metrics.space(space::MD);
    let pad_y = metrics.space(space::SM);
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + pad_x, rect.top() + pad_y),
        Pos2::new(rect.right() - pad_x, rect.bottom() - pad_y),
    );
    if inner.width() <= 0.0 || inner.height() <= 0.0 {
        return;
    }
    let title_h = metrics.px(TITLE_H);
    let title = Rect::from_min_size(inner.min, Vec2::new(inner.width(), title_h));
    let name = tr.t(nav.chosen.label_id());
    patmos_kit::paint_text(
        ui,
        title,
        &name,
        metrics.strong(TextRole::Title),
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    let rest = Rect::from_min_max(
        Pos2::new(
            inner.left(),
            (title.bottom() + metrics.space(space::XS)).min(inner.bottom()),
        ),
        inner.max,
    );
    if rest.width() <= 0.0 || rest.height() <= 0.0 {
        return;
    }
    let wide = matches!(page, Page::Plugins(_));
    let content_w = if wide {
        rest.width()
    } else {
        rest.width().min(metrics.px(CONTENT_MAX_W))
    };
    let content = Rect::from_min_size(rest.min, Vec2::new(content_w, rest.height()));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("settings-body")
            .max_rect(content)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rest);
    #[cfg(feature = "design")]
    if let Page::Draft(draft) = page {
        super::settings_design::body(&mut child, content, metrics, tr.lang() == "en", draft);
        return;
    }
    let marked = marked_setting(ui.ctx());
    let draw = |ui: &mut egui::Ui, out: &mut Out| {
        let before = out.controls.len();
        ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(space::XS));
        let mut page_ui = Form {
            ui,
            metrics,
            tr,
            out,
            card_n: 0,
        };
        match page {
            Page::Phone(page) => page_ui.phone(page),
            Page::Obs(page) => page_ui.obs(page),
            Page::Sound(page) => page_ui.sound(page),
            Page::Output(page) => page_ui.output(page),
            Page::Language(page) => page_ui.language(page),
            Page::Updates(page) => page_ui.updates(page),
            Page::Backup(page) => page_ui.backup(page),
            Page::Plugins(_) | Page::Emet(_) => {}
            #[cfg(feature = "design")]
            Page::Draft(_) => {}
        }
        if let Some(mark) = &marked {
            mark.paint(ui, metrics, &out.controls[before..], true);
        }
    };
    if let Page::Plugins(page) = page {
        super::fundo::body(&mut child, content, metrics, tr, page, out);
        return;
    }
    if let Page::Emet(page) = page {
        let before = out.controls.len();
        super::emet::body(&mut child, content, metrics, tr, page, out);
        if let Some(mark) = &marked {
            mark.paint(&mut child, metrics, &out.controls[before..], false);
        }
        return;
    }
    patmos_kit::scroll_y(&mut child, "settings-scroll", |ui| draw(ui, out));
}

/// How long a setting found by the search stays marked, in seconds.
const MARK_SECONDS: f64 = 2.5;

/// A setting the search opened, marked for a moment so the eye finds it.
#[derive(Clone)]
struct Mark {
    /// The first of these that the page draws.
    wanted: Vec<Control>,
    /// When it was first drawn. The page may take frames to open.
    since: Option<f64>,
}

fn mark_id() -> egui::Id {
    egui::Id::unique("settings-mark")
}

/// Marks one of `wanted`, the first the page has, when the page is next drawn.
pub(crate) fn mark_setting(ctx: &egui::Context, wanted: &[Control]) {
    let mark = Mark {
        wanted: wanted.to_vec(),
        since: None,
    };
    ctx.data_mut(|data| data.insert_temp(mark_id(), mark));
}

/// Whether the page drew the setting that was asked for.
#[cfg(test)]
pub(crate) fn setting_was_marked(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<Mark>(mark_id()))
        .is_some_and(|mark| mark.since.is_some())
}

fn marked_setting(ctx: &egui::Context) -> Option<Mark> {
    let mark = ctx.data(|data| data.get_temp::<Mark>(mark_id()))?;
    let now = ctx.input(|input| input.time);
    if mark.since.is_some_and(|since| now - since > MARK_SECONDS) {
        ctx.data_mut(|data| data.remove::<Mark>(mark_id()));
        return None;
    }
    Some(mark)
}

impl Mark {
    fn paint(&self, ui: &mut egui::Ui, metrics: Metrics, drawn: &[(Control, Rect)], scrolls: bool) {
        let Some(rect) = self.wanted.iter().find_map(|wanted| {
            drawn
                .iter()
                .find(|(control, _)| control == wanted)
                .map(|(_, rect)| *rect)
        }) else {
            return;
        };
        let first = self.since.is_none();
        if first && scrolls {
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
        }
        if first {
            let mut mark = self.clone();
            mark.since = Some(ui.input(|input| input.time));
            ui.data_mut(|data| data.insert_temp(mark_id(), mark));
        }
        ui.painter().rect_stroke(
            rect.expand(metrics.space(space::XS)),
            metrics.radius(radius::MD),
            Stroke::new(metrics.px(size::FOCUS_RING), ui.theme().border.focus),
            StrokeKind::Inside,
        );
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(MARK_SECONDS));
    }
}

struct Form<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    out: &'a mut Out,
    /// Next card on this form. Stable, so a card's widgets keep their ids when it moves.
    card_n: u32,
}

impl Form<'_> {
    /// Two columns side by side, each as wide as a single-column form.
    fn two_columns(&mut self, left: impl FnOnce(&mut Form<'_>), right: impl FnOnce(&mut Form<'_>)) {
        let (metrics, tr) = (self.metrics, self.tr);
        let out = &mut *self.out;
        let gap = metrics.px(patmos_kit::space::LG);
        self.ui.spacing_mut().item_spacing.x = gap;
        self.ui.columns(2, |columns| {
            let [a, b] = columns else { return };
            for ui in [&mut *a, &mut *b] {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(patmos_kit::space::XS));
            }
            left(&mut Form {
                ui: a,
                metrics,
                tr,
                out: &mut *out,
                card_n: 0,
            });
            right(&mut Form {
                ui: b,
                metrics,
                tr,
                out: &mut *out,
                card_n: 0,
            });
        });
    }

    /// Design-pixel width of the room this form has, so a control fills its window.
    fn form_w(&self) -> f32 {
        (self.ui.available_width() / self.metrics.scale.max(f32::MIN_POSITIVE))
            .floor()
            .max(1.0)
    }

    fn heading(&mut self, text: &str) -> Rect {
        let metrics = self.metrics;
        self.ui.add_space(metrics.space(space::SM));
        let height = metrics.px(size::CAPTION_H);
        let (rect, _) = self.ui.allocate_exact_size(
            Vec2::new(self.ui.available_width(), height),
            egui::Sense::hover(),
        );
        patmos_kit::paint_text(
            self.ui,
            rect,
            text,
            metrics.font(TextRole::Small),
            self.ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        rect
    }

    /// A grouped-form card: `surface.card`, medium radius, hairline border.
    fn card(&mut self, body: impl FnOnce(&mut Form<'_>)) {
        let metrics = self.metrics;
        let tr = self.tr;
        let pad = metrics.space(space::XS);
        let width = self.ui.available_width().max(1.0);
        let origin = self.ui.cursor().min;
        let salt = self.card_n;
        self.card_n = self.card_n.saturating_add(1);
        let fill_idx = self.ui.painter().add(egui::Shape::Noop);
        let stroke_idx = self.ui.painter().add(egui::Shape::Noop);
        self.ui.add_space(pad);
        let inner_w = (width - pad * 2.0).max(1.0);
        let inner_top = self.ui.cursor().top();
        let mut child = self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("settings-card", salt))
                .max_rect(Rect::from_min_size(
                    Pos2::new(origin.x + pad, inner_top),
                    Vec2::new(inner_w, metrics.px(CARD_ROOM)),
                ))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_clip_rect(self.ui.clip_rect());
        child.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(space::XS));
        body(&mut Form {
            ui: &mut child,
            metrics,
            tr,
            out: self.out,
            card_n: 0,
        });
        let used = child.min_rect().height().max(0.0);
        self.ui.add_space(used + pad);
        let rect = Rect::from_min_size(origin, Vec2::new(width, used + pad * 2.0));
        let theme = self.ui.theme();
        let corner = metrics.radius(radius::MD);
        self.ui.painter().set(
            fill_idx,
            egui::Shape::rect_filled(rect, corner, theme.surface.card),
        );
        self.ui.painter().set(
            stroke_idx,
            egui::Shape::rect_stroke(
                rect,
                corner,
                Stroke::new(metrics.px(HAIRLINE), theme.border.subtle),
                StrokeKind::Inside,
            ),
        );
        self.ui.add_space(metrics.space(space::SM));
    }

    /// Hairline between rows inside a card.
    fn card_rule(&mut self) {
        let metrics = self.metrics;
        let (rect, _) = self.ui.allocate_exact_size(
            Vec2::new(self.ui.available_width(), metrics.px(HAIRLINE)),
            egui::Sense::hover(),
        );
        self.ui
            .painter()
            .rect_filled(rect, 0.0, self.ui.theme().border.subtle);
    }

    fn note(&mut self, text: &str, color: Color32) {
        self.ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .font(self.metrics.font(TextRole::Small))
                    .color(color),
            )
            .wrap(),
        );
    }

    fn selectable(&mut self, text: &str) {
        self.ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .font(self.metrics.font(TextRole::Small))
                    .color(self.ui.theme().text.primary),
            )
            .selectable(true)
            .wrap(),
        );
    }

    fn record(&mut self, control: Control, rect: Rect) {
        self.out.controls.push((control, rect));
    }

    /// A button that records itself as `control` and pushes `intent` when pressed.
    fn press(&mut self, control: Control, label: &str, intent: Intent) {
        self.press_wide(control, label, intent, patmos_kit::BUTTON_W);
    }

    /// [`Self::press`] with a width, for a label longer than the standard button holds.
    fn press_wide(&mut self, control: Control, label: &str, intent: Intent, width: f32) {
        self.press_with(
            control,
            label,
            intent,
            patmos_kit::Button::new(label),
            width,
        );
    }

    fn press_with(
        &mut self,
        control: Control,
        label: &str,
        intent: Intent,
        button: patmos_kit::Button<'_>,
        width: f32,
    ) {
        let response = button.width(patmos_kit::Width::Fixed(width)).show(
            self.ui,
            self.metrics,
            (control, label),
        );
        self.record(control, response.rect);
        if response.intent.is_some() {
            self.out.intents.push(intent);
        }
    }

    fn switch(&mut self, control: Control, label: &str, on: bool) -> bool {
        let response = patmos_kit::switch(
            self.ui,
            self.metrics,
            control,
            patmos_kit::Switch {
                label,
                on,
                enabled: true,
                width: self.form_w(),
            },
        );
        self.record(control, response.rect);
        response.intent.is_some()
    }

    /// A captioned text field with a help line. Returns the new text when it changed, and
    /// whether it was committed (Enter or focus lost).
    #[allow(clippy::too_many_arguments)]
    fn field(
        &mut self,
        control: Control,
        caption: &str,
        help: Option<&str>,
        value: &str,
        hint: &str,
        password: bool,
        number: bool,
    ) -> (Option<String>, bool) {
        let mut text = value.to_owned();
        let metrics = self.metrics;
        let width = self.form_w();
        let shown = patmos_kit::Field {
            label: caption,
            help,
            error: None,
            inline: false,
            no_help: false,
        }
        .show(
            self.ui,
            metrics,
            control,
            width,
            patmos_kit::size::CONTROL,
            |ui, control_rect, invalid| {
                patmos_kit::edit_in(
                    ui,
                    metrics,
                    control_rect,
                    patmos_kit::TextInput {
                        text: &mut text,
                        hint,
                        enabled: true,
                        on: false,
                        width,
                        password,
                        number,
                        focus: false,
                        select_all: false,
                        invalid,
                    },
                )
            },
        );
        self.record(control, shown.control);
        match shown.inner.intent {
            Some(patmos_kit::TextIntent::Changed) => (Some(text), false),
            Some(patmos_kit::TextIntent::Committed) => (None, true),
            None => (None, false),
        }
    }

    /// One button per label, one column. Returns the chosen index.
    fn pick(
        &mut self,
        control: Control,
        labels: &[&str],
        selected: Option<usize>,
        columns: usize,
    ) -> Option<usize> {
        let response = patmos_kit::choice_grid(
            self.ui,
            self.metrics,
            control,
            patmos_kit::ChoiceGrid {
                labels,
                selected,
                columns,
                enabled: true,
                item_enabled: &[],
                width: self.form_w(),
            },
        );
        self.record(control, response.rect);
        response
            .intent
            .map(|patmos_kit::ChoiceIntent::Choose(index)| index)
    }

    /// Three steps: the switch, the code for the camera, then the phones.
    fn phone(&mut self, page: &PhoneIn) {
        self.two_columns(
            |form| form.card(|form| form.phone_connect(page)),
            |form| {
                form.phone_list(page);
                if page.on {
                    form.phone_help(page);
                }
            },
        );
    }

    fn phone_connect(&mut self, page: &PhoneIn) {
        let label = self.tr.t("remote");
        if self.switch(Control::PhoneSwitch, &label, page.on) {
            self.out.intents.push(Intent::PhoneSwitch(!page.on));
        }
        self.card_rule();
        self.note(&page.status, tone_color(&self.ui.theme(), Tone::Neutral));
        if !page.on {
            return;
        }
        if let Some(message) = &page.no_address {
            self.note(message, self.ui.theme().black_text);
            return;
        }
        let side = self.metrics.px(QR_SIZE);
        let (square, _) = self.ui.allocate_exact_size(
            Vec2::new(self.ui.available_width(), side),
            egui::Sense::hover(),
        );
        if let Some(texture) = &page.qr {
            let at = Rect::from_center_size(square.center(), Vec2::splat(side));
            egui::Image::from_texture(texture).paint_at(self.ui, at);
        }
        let aim = self.tr.t("remote-aim");
        self.note(&aim, self.ui.theme().text.primary);
    }

    fn phone_list(&mut self, page: &PhoneIn) {
        let heading = self.tr.t("remote-paired");
        let paired = self.heading(&heading);
        self.record(Control::PhonePaired, paired);
        self.card(|form| {
            // Its line is kept, so a pairing moves no row.
            let (line, _) = form.ui.allocate_exact_size(
                Vec2::new(form.ui.available_width(), form.metrics.px(size::HELP_H)),
                egui::Sense::hover(),
            );
            if let Some(joined) = &page.joined {
                patmos_kit::paint_text(
                    form.ui,
                    line,
                    joined,
                    form.metrics.font(TextRole::Small),
                    form.ui.theme().accent.light,
                    Align2::LEFT_CENTER,
                );
            }
            if page.paired.is_empty() {
                let none = form.tr.t("remote-none");
                form.note(&none, form.ui.theme().text.muted);
            }
            for (index, phone) in page.paired.iter().enumerate() {
                form.card_rule();
                form.phone_row(index, phone);
            }
        });
    }

    /// "Celular do louvor · conectado", with "Desconectar" at the right.
    fn phone_row(&mut self, index: usize, phone: &PairedPhone) {
        let metrics = self.metrics;
        let (row, _) = self.ui.allocate_exact_size(
            Vec2::new(self.ui.available_width(), metrics.px(size::CONTROL)),
            egui::Sense::hover(),
        );
        let width = metrics.px(DISCONNECT_W).min(row.width());
        let at = Rect::from_min_max(Pos2::new(row.right() - width, row.top()), row.max);
        let label = self.tr.t("remote-revoke");
        let mut child = self.ui.new_child(egui::UiBuilder::new().max_rect(at));
        let response = patmos_kit::Button::new(&label)
            .purpose(Purpose::Plain)
            .width(patmos_kit::Width::Fixed(DISCONNECT_W))
            .show(&mut child, metrics, ("phone-disconnect", phone.id));
        self.record(Control::PhoneRevoke(index), response.rect);
        if response.intent.is_some() {
            self.out.intents.push(Intent::PhoneRevoke(phone.id));
        }
        let text = Rect::from_min_max(
            row.min,
            Pos2::new(at.left() - metrics.space(space::SM), row.bottom()),
        );
        let font = metrics.font(TextRole::Body);
        let line = format!("{} · {}", phone.name, phone.seen);
        let line = patmos_kit::ellipsize(self.ui, &line, font.clone(), text.width());
        patmos_kit::paint_text(
            self.ui,
            text,
            &line,
            font,
            self.ui.theme().text.primary,
            Align2::LEFT_CENTER,
        );
    }

    /// What to try when the camera does not get there: another address, or typing it.
    fn phone_help(&mut self, page: &PhoneIn) {
        let label = self.tr.t("remote-help");
        let response = patmos_kit::Button::new(&label)
            .on(page.help)
            .width(patmos_kit::Width::Fixed(patmos_kit::BUTTON_W))
            .show(self.ui, self.metrics, Control::PhoneHelp);
        self.record(Control::PhoneHelp, response.rect);
        if response.intent.is_some() {
            self.out.intents.push(Intent::PhoneHelp);
        }
        if !page.help {
            return;
        }
        self.card(|form| {
            let guests = form.tr.t("remote-help-wifi");
            form.note(&guests, form.ui.theme().text.muted);
            if let Some(url) = &page.pairing_url {
                let typed = form.tr.t("remote-help-type");
                form.note(&typed, form.ui.theme().text.muted);
                form.selectable(url);
            }
            if page.addresses.len() > 1 {
                let other = form.tr.t("remote-help-other");
                form.note(&other, form.ui.theme().text.muted);
                let labels: Vec<&str> = page.addresses.iter().map(String::as_str).collect();
                if let Some(index) = form.pick(Control::PhoneAddress, &labels, page.chosen, 2) {
                    form.out.intents.push(Intent::PhoneAddress(index));
                }
            }
        });
    }

    /// Two cards by purpose: the lyrics on the stream, then the scenes a video switches.
    fn obs(&mut self, page: &ObsIn) {
        let commit = std::cell::Cell::new(false);
        self.card(|form| form.obs_links(&page.links));
        self.card(|form| form.obs_scenes(page, &commit));
        if commit.get() {
            self.out.intents.push(Intent::ObsCommit);
        }
    }

    /// The switch with what OBS says beside it. The fields show only while it is on.
    fn obs_scenes(&mut self, page: &ObsIn, commit_all: &std::cell::Cell<bool>) {
        let metrics = self.metrics;
        let (row, _) = self.ui.allocate_exact_size(
            Vec2::new(self.ui.available_width(), metrics.px(OBS_STATUS_H)),
            egui::Sense::hover(),
        );
        let switch_w = metrics.px(OBS_SWITCH_W).min(row.width());
        let mut child = self
            .ui
            .new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(
                row.min,
                Vec2::new(switch_w, metrics.px(size::CONTROL)),
            )));
        let label = self.tr.t("obs-connect");
        let response = patmos_kit::switch(
            &mut child,
            metrics,
            Control::ObsSwitch,
            patmos_kit::Switch {
                label: &label,
                on: page.on,
                enabled: true,
                width: OBS_SWITCH_W,
            },
        );
        self.record(Control::ObsSwitch, response.rect);
        if response.intent.is_some() {
            self.out.intents.push(Intent::ObsSwitch(!page.on));
            self.out.intents.push(Intent::ObsCommit);
        }
        let beside = Rect::from_min_max(
            Pos2::new(row.left() + switch_w + metrics.space(space::SM), row.top()),
            row.max,
        );
        let mut status = page.status.clone();
        if let Some(name) = &page.missing_input {
            let missing = self
                .tr
                .t_args("obs-source-missing", &[("name", name.clone())]);
            status = format!("{status} · {missing}");
        }
        let color = if page.missing_input.is_some() {
            self.ui.theme().black_text
        } else {
            tone_color(&self.ui.theme(), page.tone)
        };
        let mut beside_ui = self.ui.new_child(
            egui::UiBuilder::new()
                .max_rect(beside)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        beside_ui.add(
            egui::Label::new(
                egui::RichText::new(status)
                    .font(metrics.font(TextRole::Small))
                    .color(color),
            )
            .wrap(),
        );
        if !page.on {
            return;
        }
        self.card_rule();
        let mut left_commit = false;
        let mut right_commit = false;
        self.two_columns(
            |form| form.obs_connection(page, &mut left_commit),
            |form| form.obs_playback_fields(page, commit_all, &mut right_commit),
        );
        commit_all.set(commit_all.get() | left_commit | right_commit);
    }

    fn obs_connection(&mut self, page: &ObsIn, commit: &mut bool) {
        let mut host_done = false;
        let mut port_done = false;
        self.two_columns(
            |form| {
                let caption = form.tr.t("obs-host");
                let (text, done) = form.field(
                    Control::ObsHost,
                    &caption,
                    None,
                    &page.host,
                    "192.168.0.20",
                    false,
                    false,
                );
                host_done = done;
                if let Some(text) = text {
                    form.out.intents.push(Intent::ObsHost(text));
                }
            },
            |form| {
                let caption = form.tr.t("obs-port");
                let (text, done) = form.field(
                    Control::ObsPort,
                    &caption,
                    None,
                    &page.port,
                    "",
                    false,
                    false,
                );
                port_done = done;
                if let Some(text) = text {
                    form.out.intents.push(Intent::ObsPort(text));
                }
            },
        );
        *commit |= host_done | port_done;
        let caption = self.tr.t("obs-password");
        let note = self.tr.t("obs-password-note");
        let (text, done) = self.field(
            Control::ObsPassword,
            &caption,
            Some(&note),
            &page.password,
            "",
            true,
            false,
        );
        *commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::ObsPassword(text));
        }
        let hint = self.tr.t("obs-ws-hint");
        self.note(&hint, self.ui.theme().text.muted);
        let test = self.tr.t("obs-test");
        let response = patmos_kit::Button::new(&test)
            .width(patmos_kit::Width::Fixed(patmos_kit::BUTTON_W))
            .enabled(page.can_test)
            .show(self.ui, self.metrics, Control::ObsTest);
        self.record(Control::ObsTest, response.rect);
        if page.can_test && response.intent.is_some() {
            self.out.intents.push(Intent::ObsTest);
        }
    }

    fn obs_playback_fields(
        &mut self,
        page: &ObsIn,
        commit_all: &std::cell::Cell<bool>,
        commit: &mut bool,
    ) {
        let caption = self.tr.t("obs-media-input");
        let (text, done) = self.field(
            Control::ObsMediaInput,
            &caption,
            None,
            &page.media_input,
            "",
            false,
            false,
        );
        *commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::ObsMediaInput(text));
        }
        commit_all.set(commit_all.get() | *commit);
        let off = self.tr.t("obs-scene-off");
        let caption = self.tr.t("obs-scene-during");
        if let Some(scene) = self.scene_pick(
            Control::ObsSceneDuring,
            &caption,
            &off,
            &page.scenes,
            &page.scene_during,
        ) {
            self.out.intents.push(Intent::ObsSceneDuring(scene));
            self.out.intents.push(Intent::ObsCommit);
        }
        let caption = self.tr.t("obs-scene-after");
        if let Some(scene) = self.scene_pick(
            Control::ObsSceneAfter,
            &caption,
            &off,
            &page.scenes,
            &page.scene_after,
        ) {
            self.out.intents.push(Intent::ObsSceneAfter(scene));
            self.out.intents.push(Intent::ObsCommit);
        }
    }

    /// "Desligada", then every scene, then a saved scene OBS no longer lists.
    fn scene_pick(
        &mut self,
        control: Control,
        caption: &str,
        off: &str,
        scenes: &[String],
        current: &str,
    ) -> Option<String> {
        self.note(caption, self.ui.theme().text.muted);
        let mut names: Vec<&str> = scenes.iter().map(String::as_str).collect();
        if !current.is_empty() && !names.contains(&current) {
            names.push(current);
        }
        let mut labels = vec![off];
        labels.extend(names.iter().copied());
        let selected = if current.is_empty() {
            Some(0)
        } else {
            names
                .iter()
                .position(|name| *name == current)
                .map(|index| index + 1)
        };
        let index = self.pick(control, &labels, selected, 2)?;
        Some(if index == 0 {
            String::new()
        } else {
            names[index - 1].to_owned()
        })
    }

    /// One link per page, on the address Patmos picked, and the three steps in OBS.
    fn obs_links(&mut self, links: &ObsLinks) {
        let heading = self.tr.t("obs-card-lyrics");
        self.heading(&heading);
        if !links.remote_on {
            let text = self.tr.t("obs-off");
            self.note(&text, self.ui.theme().text.primary);
            let label = self.tr.t("obs-turn-on");
            self.press(Control::ObsRemoteOn, &label, Intent::ObsRemoteOn);
            return;
        }
        if links.keep_note {
            let note = self.tr.t("obs-keep");
            self.note(&note, self.ui.theme().text.muted);
        }
        if let Some(message) = &links.no_address {
            self.note(message, self.ui.theme().text.muted);
        }
        let mut index = 0;
        for page in &links.pages {
            self.obs_link(index, &page.label, &page.url);
            index += 1;
        }
        // The other addresses take the steps' place, so the page does not grow past the window.
        if !links.pages.is_empty() && !links.other {
            for step in ["obs-step-1", "obs-step-2", "obs-step-3"] {
                let step = self.tr.t(step);
                self.note(&step, self.ui.theme().text.muted);
            }
        }
        let others = links.pages.iter().any(|page| !page.others.is_empty());
        let label = self.tr.t(if links.has_link {
            "obs-new-link"
        } else {
            "obs-generate"
        });
        let other = self.tr.t("obs-other");
        let width = patmos_kit::BUTTON_W;
        let row = self.ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = self.metrics.space(space::SM);
            let new = patmos_kit::Button::new(&label)
                .width(patmos_kit::Width::Fixed(width))
                .show(ui, self.metrics, Control::ObsLink);
            let other = others.then(|| {
                patmos_kit::Button::new(&other)
                    .on(links.other)
                    .width(patmos_kit::Width::Fixed(width))
                    .show(ui, self.metrics, Control::ObsOtherAddress)
            });
            (new, other)
        });
        let (new, other) = row.inner;
        self.record(Control::ObsLink, new.rect);
        if new.intent.is_some() {
            self.out.intents.push(Intent::ObsLink);
        }
        if let Some(response) = other {
            self.record(Control::ObsOtherAddress, response.rect);
            if response.intent.is_some() {
                self.out.intents.push(Intent::ObsOtherAddress);
            }
        }
        if !links.other {
            return;
        }
        for page in &links.pages {
            for url in &page.others {
                self.obs_link(index, &page.label, url);
                index += 1;
            }
        }
    }

    /// The page's name, its address to select, and "Copiar" at the right.
    fn obs_link(&mut self, index: usize, label: &str, url: &str) {
        let metrics = self.metrics;
        let (row, _) = self.ui.allocate_exact_size(
            Vec2::new(self.ui.available_width(), metrics.px(size::CONTROL)),
            egui::Sense::hover(),
        );
        let gap = metrics.space(space::SM);
        let copy_w = metrics.px(patmos_kit::BUTTON_W).min(row.width());
        let at = Rect::from_min_max(Pos2::new(row.right() - copy_w, row.top()), row.max);
        let copy = self.tr.t("obs-copy");
        let mut child = self.ui.new_child(egui::UiBuilder::new().max_rect(at));
        let response = patmos_kit::Button::new(&copy)
            .width(patmos_kit::Width::Fixed(patmos_kit::BUTTON_W))
            .show(&mut child, metrics, Control::ObsCopy(index));
        self.record(Control::ObsCopy(index), response.rect);
        if response.intent.is_some() {
            self.out.intents.push(Intent::Copy(url.to_owned()));
        }
        let name = Rect::from_min_size(row.min, Vec2::new(metrics.px(OBS_NAME_W), row.height()));
        patmos_kit::paint_text(
            self.ui,
            name,
            label,
            metrics.font(TextRole::Body),
            self.ui.theme().text.primary,
            Align2::LEFT_CENTER,
        );
        let address = Rect::from_min_max(
            Pos2::new(name.right() + gap, row.top()),
            Pos2::new((at.left() - gap).max(name.right() + gap), row.bottom()),
        );
        let mut text = self.ui.new_child(
            egui::UiBuilder::new()
                .max_rect(address)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        text.add(
            egui::Label::new(
                egui::RichText::new(url)
                    .font(metrics.font(TextRole::Small))
                    .color(text.theme().text.soft),
            )
            .selectable(true)
            .truncate(),
        );
    }

    fn language(&mut self, page: &LanguageIn) {
        let heading = self.tr.t("floating-language");
        self.heading(&heading);
        self.card(|form| {
            let labels = LANGUAGES.map(|(_, name)| name);
            if let Some(index) = form.pick(Control::Language, &labels, Some(page.selected), 2) {
                form.out.intents.push(Intent::Language(index));
            }
            if page.restart {
                let text = form.tr.t("language-restart");
                form.note(&text, form.ui.theme().text.muted);
            }
        });
    }

    fn sound(&mut self, page: &SoundIn) {
        let heading = self.tr.t("sound-device");
        self.heading(&heading);
        self.card(|form| {
            let labels: Vec<&str> = page
                .devices
                .iter()
                .map(|device| device.label.as_str())
                .collect();
            if let Some(index) = form.pick(Control::SoundDevice, &labels, page.selected, 1) {
                form.out
                    .intents
                    .push(Intent::SoundDevice(page.devices[index].name.clone()));
            }
            if page.loading {
                let text = form.tr.t("sound-devices-loading");
                form.note(&text, form.ui.theme().text.muted);
            }
        });
        let heading = self
            .tr
            .t_args("settings-sound-volume", &[("n", page.percent.to_string())]);
        self.heading(&heading);
        self.card(|form| {
            let response = patmos_kit::slider(
                form.ui,
                form.metrics,
                Control::SoundVolume,
                patmos_kit::Slider {
                    label: &heading,
                    value: page.volume,
                    enabled: true,
                    width: form.form_w(),
                },
            );
            form.record(Control::SoundVolume, response.rect);
            if let Some(patmos_kit::SliderIntent::Set(fraction)) = response.intent {
                form.out.intents.push(Intent::SoundVolume(fraction));
            }
            form.card_rule();
            let label = form.tr.t("sound-mute");
            if form.switch(Control::SoundMute, &label, page.muted) {
                form.out.intents.push(Intent::SoundMute(!page.muted));
            }
        });
        let heading = self.tr.t("sound-test-heading");
        self.heading(&heading);
        self.card(|form| {
            let label = form.tr.t("sound-test");
            let response = patmos_kit::Button::new(&label)
                .icon(patmos_kit::Icon::Play)
                .enabled(page.test)
                .show(form.ui, form.metrics, (Control::SoundTest, label.as_str()));
            form.record(Control::SoundTest, response.rect);
            if response.intent.is_some() {
                form.out.intents.push(Intent::SoundTest);
            }
            let text = form.tr.t(if page.muted {
                "sound-test-muted"
            } else {
                "sound-test-hint"
            });
            form.note(&text, form.ui.theme().text.muted);
        });
    }

    fn output(&mut self, page: &OutputIn) {
        let heading = self.tr.t("settings-church-screen");
        let title = self.heading(&heading);
        if page.windowed || page.screens.is_empty() {
            self.record(Control::OutputScreens, title);
        }
        self.card(|form| {
            if page.windowed {
                let text = form.tr.t("settings-output-windowed");
                form.note(&text, form.ui.theme().text.muted);
            } else {
                form.screens(page);
                let text = form.tr.t(if page.program_only {
                    "settings-output-program-only-hint"
                } else {
                    "settings-output-hint"
                });
                form.note(&text, form.ui.theme().text.muted);
            }
            form.card_rule();
            form.test_button(page);
            form.card_rule();
            form.smooth_row(page);
            form.lyric_row(page);
            form.resume_row(page);
        });
    }

    fn screens(&mut self, page: &OutputIn) {
        if page.screens.is_empty() {
            return;
        }
        let metrics = self.metrics;
        let gap = metrics.px(SCREEN_GAP);
        // One more drawing than there are screens: "Só no Programa".
        let count = page.screens.len() as f32 + 1.0;
        let room = self.ui.available_width();
        let width = ((room - gap * (count - 1.0)) / count)
            .min(metrics.px(SCREEN_MAX_W))
            .max(1.0);
        let face_h = width * FACE_H;
        let name_h = metrics.px(size::CAPTION_H);
        let res_h = metrics.px(size::HELP_H);
        let stand = metrics.px(NECK_H + STAND_H);
        let height = face_h + stand + metrics.px(space::XS) + name_h + res_h;
        let (row, _) = self
            .ui
            .allocate_exact_size(Vec2::new(room, height), egui::Sense::hover());
        let cell = |index: usize| {
            let left = row.left() + index as f32 * (width + gap);
            Rect::from_min_size(Pos2::new(left, row.top()), Vec2::new(width, height))
        };
        for (index, screen) in page.screens.iter().enumerate() {
            let resolution = self.tr.t_args(
                "size-pixels",
                &[
                    ("width", screen.width.to_string()),
                    ("height", screen.height.to_string()),
                ],
            );
            let chosen = !page.program_only && page.monitor == index;
            let control = Control::OutputScreen(index);
            if self.screen(cell(index), control, &screen.name, &resolution, chosen) {
                self.out.intents.push(Intent::OutputMonitor(index));
            }
        }
        let name = self.tr.t("settings-screen-program-only");
        let detail = self.tr.t("settings-screen-program-only-detail");
        let last = cell(page.screens.len());
        let control = Control::OutputProgramOnly;
        if self.screen(last, control, &name, &detail, page.program_only) {
            self.out.intents.push(Intent::OutputProgramOnly);
        }
        self.record(Control::OutputScreens, row);
    }

    /// One drawing of a screen with its two lines. True when it was clicked.
    fn screen(
        &mut self,
        cell: Rect,
        control: Control,
        label: &str,
        detail: &str,
        chosen: bool,
    ) -> bool {
        let metrics = self.metrics;
        let theme = self.ui.theme();
        let face_h = cell.width() * FACE_H;
        let name_h = metrics.px(size::CAPTION_H);
        let res_h = metrics.px(size::HELP_H);
        let face = Rect::from_min_size(cell.min, Vec2::new(cell.width(), face_h));
        let response = self
            .ui
            .interact(
                cell,
                self.ui.scope_id().with(("settings-screen", control)),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        response
            .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, label));
        self.ui
            .painter()
            .rect_filled(face, metrics.radius(radius::MD), theme.surface.control);
        let neck = Rect::from_center_size(
            Pos2::new(face.center().x, face.bottom() + metrics.px(NECK_H) * 0.5),
            Vec2::new(metrics.px(STAND_W) * 0.35, metrics.px(NECK_H)),
        );
        self.ui
            .painter()
            .rect_filled(neck, 0.0, theme.surface.control);
        let stand = Rect::from_center_size(
            Pos2::new(
                face.center().x,
                face.bottom() + metrics.px(NECK_H) + metrics.px(STAND_H) * 0.5,
            ),
            Vec2::new(metrics.px(STAND_W), metrics.px(STAND_H)),
        );
        self.ui
            .painter()
            .rect_filled(stand, metrics.radius(radius::SM), theme.surface.control);
        self.ui.painter().rect_stroke(
            face,
            metrics.radius(radius::MD),
            Stroke::new(metrics.px(HAIRLINE), theme.border.subtle),
            StrokeKind::Inside,
        );
        if chosen {
            self.ui.painter().rect_stroke(
                face,
                metrics.radius(radius::MD),
                Stroke::new(metrics.px(SCREEN_STROKE), theme.accent.base),
                StrokeKind::Inside,
            );
        }
        if response.has_focus() {
            self.ui.painter().rect_stroke(
                cell,
                metrics.radius(radius::MD),
                Stroke::new(metrics.px(HAIRLINE), theme.border.focus),
                StrokeKind::Inside,
            );
        }
        let name_top = face.bottom() + metrics.px(NECK_H + STAND_H) + metrics.px(space::XS);
        let name = Rect::from_min_size(
            Pos2::new(cell.left(), name_top),
            Vec2::new(cell.width(), name_h),
        );
        let shown =
            patmos_kit::ellipsize(self.ui, label, metrics.strong(TextRole::Body), name.width());
        patmos_kit::paint_text(
            self.ui,
            name,
            &shown,
            metrics.strong(TextRole::Body),
            theme.text.primary,
            Align2::CENTER_CENTER,
        );
        let res = Rect::from_min_size(
            Pos2::new(cell.left(), name.bottom()),
            Vec2::new(cell.width(), res_h),
        );
        patmos_kit::paint_text(
            self.ui,
            res,
            &patmos_kit::ellipsize(self.ui, detail, metrics.font(TextRole::Small), res.width()),
            metrics.font(TextRole::Small),
            theme.text.soft,
            Align2::CENTER_CENTER,
        );
        self.record(control, cell);
        response.clicked()
    }

    fn test_button(&mut self, page: &OutputIn) {
        let label = self.tr.t("settings-test-pattern");
        let response = patmos_kit::Button::new(&label)
            .on(page.test_on && page.output_open)
            .enabled(page.output_open)
            .show(self.ui, self.metrics, (Control::OutputTest, label.as_str()));
        self.record(Control::OutputTest, response.rect);
        if response.intent.is_some() && page.output_open {
            self.out.intents.push(Intent::OutputTest(!page.test_on));
        }
    }

    fn smooth_row(&mut self, page: &OutputIn) {
        let label = self.tr.t("settings-lyric-smooth");
        if self.switch(Control::LyricSmooth, &label, page.lyric_smooth) {
            self.out
                .intents
                .push(Intent::LyricSmooth(!page.lyric_smooth));
        }
    }

    fn lyric_row(&mut self, page: &OutputIn) {
        let metrics = self.metrics;
        let label = self.tr.t("settings-lyric-change");
        let height = metrics.px(size::CONTROL);
        let room = self.ui.available_width();
        let (row, _) = self
            .ui
            .allocate_exact_size(Vec2::new(room, height), egui::Sense::hover());
        let label_w = metrics.px(LYRIC_LABEL_W).min(room);
        let field_w = metrics.px(LYRIC_FIELD_W);
        let gap = metrics.px(space::MD);
        let label_rect = Rect::from_min_size(row.min, Vec2::new(label_w, height));
        patmos_kit::paint_text(
            self.ui,
            label_rect,
            &label,
            metrics.font(TextRole::Body),
            self.ui.theme().text.primary,
            Align2::LEFT_CENTER,
        );
        let field = Rect::from_min_size(
            Pos2::new(row.right() - field_w, row.top()),
            Vec2::new(field_w, height),
        );
        let slider_left = label_rect.right() + gap;
        let slider_w = (field.left() - gap - slider_left).max(1.0);
        let slider_rect = Rect::from_min_size(
            Pos2::new(slider_left, row.top()),
            Vec2::new(slider_w, height),
        );
        let fraction = (page.lyric_fade_ms as f32 / LYRIC_SLIDER_MAX).clamp(0.0, 1.0);
        let mut slider_ui = patmos_kit::place(self.ui, slider_rect, "lyric-slider");
        let response = patmos_kit::slider(
            &mut slider_ui,
            metrics,
            Control::LyricSlider,
            patmos_kit::Slider {
                label: &label,
                value: fraction,
                enabled: page.lyric_smooth,
                width: slider_w / metrics.scale.max(f32::MIN_POSITIVE),
            },
        );
        self.record(Control::LyricSlider, response.rect);
        if let Some(patmos_kit::SliderIntent::Set(next)) = response.intent {
            let ms = (next * LYRIC_SLIDER_MAX).round() as u32;
            self.out.intents.push(Intent::LyricFadeMs(ms));
        }
        let mut text = page.lyric_fade_ms.to_string();
        let mut field_ui = patmos_kit::place(self.ui, field, "lyric-field");
        let edited = patmos_kit::edit_in(
            &mut field_ui,
            metrics,
            field,
            patmos_kit::TextInput {
                text: &mut text,
                hint: "100",
                enabled: page.lyric_smooth,
                on: false,
                width: LYRIC_FIELD_W,
                password: false,
                number: true,
                focus: false,
                select_all: false,
                invalid: false,
            },
        );
        self.record(Control::LyricFade, field);
        if matches!(edited.intent, Some(patmos_kit::TextIntent::Changed)) {
            self.out.intents.push(Intent::LyricFade(text));
        }
    }

    fn resume_row(&mut self, page: &OutputIn) {
        let label = self.tr.t("settings-resume-live");
        if self.switch(Control::ResumeLive, &label, page.resume_live) {
            self.out.intents.push(Intent::ResumeLive(!page.resume_live));
        }
        let text = self.tr.t("settings-resume-live-hint");
        self.note(&text, self.ui.theme().text.muted);
    }

    fn backup(&mut self, page: &BackupIn) {
        self.card(|form| {
            let wide = form.form_w();
            let muted = form.ui.theme().text.muted;
            for key in ["backup-what", "backup-without"] {
                let text = form.tr.t(key);
                form.note(&text, muted);
            }
            // The buttons come before what changes, so they never move.
            let label = form.tr.t("backup-save");
            form.press_wide(Control::BackupSave, &label, Intent::BackupSave, wide);
            let label = form.tr.t("backup-restore");
            form.press_wide(Control::BackupRestore, &label, Intent::BackupRestore, wide);
            let text = form.tr.t("backup-restore-hint");
            form.note(&text, muted);
            let last = match &page.last {
                Some(when) => form.tr.t_args("backup-last", &[("when", when.clone())]),
                None => form.tr.t("backup-never"),
            };
            form.note(&last, form.ui.theme().text.primary);
            if let Some(note) = &page.note {
                let theme = form.ui.theme();
                let (text, color) = match note {
                    BackupNote::Saved(file) => (
                        form.tr.t_args("backup-saved", &[("file", file.clone())]),
                        theme.accent.light,
                    ),
                    BackupNote::Ready => (form.tr.t("backup-ready"), theme.black_text),
                    BackupNote::Live => (form.tr.t("backup-live"), theme.black_text),
                    BackupNote::Damaged => (form.tr.t("backup-damaged"), theme.black_text),
                    BackupNote::Newer => (form.tr.t("backup-newer"), theme.black_text),
                    BackupNote::Failed => (form.tr.t("error-file"), theme.black_text),
                };
                form.note(&text, color);
            }
        });
    }

    fn updates(&mut self, page: &UpdatesIn) {
        self.card(|form| {
            let wide = form.form_w();
            let current = form.tr.t_args(
                "settings-updates-current",
                &[("version", page.current.clone())],
            );
            form.heading(&current);
            let busy = matches!(
                page.state,
                UpdateState::Checking | UpdateState::Downloading { .. }
            );
            if !busy {
                let label = form.tr.t("settings-updates-check");
                form.press_wide(Control::UpdatesCheck, &label, Intent::UpdatesCheck, wide);
            }
            match &page.state {
                UpdateState::Idle => {}
                UpdateState::Checking => {
                    let text = form.tr.t("settings-updates-checking");
                    form.note(&text, form.ui.theme().text.muted);
                }
                UpdateState::UpToDate => {
                    let text = form.tr.t("settings-updates-latest");
                    form.note(&text, form.ui.theme().accent.light);
                }
                UpdateState::Failed(problem) => {
                    let text = form.tr.t(problem_id(*problem));
                    form.note(&text, form.ui.theme().black_text);
                }
                UpdateState::Available {
                    version,
                    notes,
                    installable,
                } => {
                    let title = form
                        .tr
                        .t_args("settings-updates-new", &[("version", version.clone())]);
                    form.heading(&title);
                    if !notes.is_empty() {
                        let label = form.tr.t("settings-updates-notes");
                        form.note(&label, form.ui.theme().text.muted);
                        form.selectable(&shorten(notes, NOTES_CHARS));
                    }
                    if *installable {
                        let label = form.tr.t("settings-updates-install");
                        form.press_wide(
                            Control::UpdatesInstall,
                            &label,
                            Intent::UpdatesInstall,
                            wide,
                        );
                    } else {
                        let hint = form.tr.t("settings-updates-manual");
                        form.note(&hint, form.ui.theme().text.muted);
                        let label = form.tr.t("settings-updates-open-page");
                        form.press_wide(
                            Control::UpdatesOpenPage,
                            &label,
                            Intent::UpdatesOpenPage,
                            wide,
                        );
                    }
                }
                UpdateState::Confirming { version } => {
                    let title = form
                        .tr
                        .t_args("settings-updates-new", &[("version", version.clone())]);
                    form.heading(&title);
                    let text = form.tr.t("settings-updates-confirm-live");
                    form.note(&text, form.ui.theme().black_text);
                    let label = form.tr.t("settings-updates-confirm");
                    form.press_wide(
                        Control::UpdatesConfirm,
                        &label,
                        Intent::UpdatesConfirm,
                        wide,
                    );
                    let label = form.tr.t("settings-updates-cancel");
                    form.press_wide(Control::UpdatesCancel, &label, Intent::UpdatesCancel, wide);
                }
                UpdateState::Downloading { percent } => {
                    let text = match percent {
                        Some(percent) => form.tr.t_args(
                            "settings-updates-downloading",
                            &[("percent", percent.to_string())],
                        ),
                        None => form.tr.t("settings-updates-downloading-unknown"),
                    };
                    form.note(&text, form.ui.theme().text.primary);
                }
                UpdateState::Ready => {
                    let text = form.tr.t("settings-updates-ready");
                    form.note(&text, form.ui.theme().black_text);
                    let label = form.tr.t("settings-updates-install-now");
                    form.press_wide(
                        Control::UpdatesInstallNow,
                        &label,
                        Intent::UpdatesInstallNow,
                        wide,
                    );
                }
            }
        });
        self.card(|form| {
            let label = form.tr.t("settings-updates-auto");
            if form.switch(Control::UpdatesCheckOnOpen, &label, page.check_on_open) {
                form.out
                    .intents
                    .push(Intent::UpdatesCheckOnOpen(!page.check_on_open));
            }
        });
        if page.has_log {
            self.card(|form| {
                let label = form.tr.t("settings-updates-log");
                let wide = form.form_w();
                form.press_with(
                    Control::RevealLog,
                    &label,
                    Intent::RevealLog,
                    patmos_kit::Button::new(&label).variant(patmos_kit::Variant::Ghost),
                    wide,
                );
                let caption = form.tr.t("settings-updates-log-caption");
                form.note(&caption, form.ui.theme().text.muted);
            });
        }
    }
}

/// The release notes stop here on the page; the rest is on the release page.
const NOTES_CHARS: usize = 900;

pub(crate) fn problem_id(problem: UpdateProblem) -> &'static str {
    match problem {
        UpdateProblem::NotFound => "settings-updates-error-not-found",
        UpdateProblem::Network => "settings-updates-error-network",
        UpdateProblem::Malformed => "settings-updates-error-malformed",
        UpdateProblem::Missing => "settings-updates-error-missing",
        UpdateProblem::Hash => "settings-updates-error-hash",
        UpdateProblem::Disk => "settings-updates-error-disk",
        UpdateProblem::Install => "settings-updates-error-install",
    }
}

/// `text` cut at `limit` characters, with an ellipsis when something was left out.
fn shorten(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(limit).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use eframe::egui::Pos2;

    use super::*;

    const WIDTH: f32 = 880.0;

    fn tr() -> Tr {
        Tr::new("pt-BR")
    }

    fn quiet() -> Nav {
        Nav::quiet(Row::Output)
    }

    /// One frame of `page` in a body tall enough that nothing scrolls.
    fn render(ctx: &egui::Context, page: &Page, events: Vec<egui::Event>) -> Out {
        render_nav(ctx, page, &quiet(), events)
    }

    fn render_nav(ctx: &egui::Context, page: &Page, nav: &Nav, events: Vec<egui::Event>) -> Out {
        let metrics = Metrics::new(1.0);
        let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(WIDTH, 2400.0));
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 2600.0))),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(body(ui, rect, metrics, &tr(), page, nav));
            },
        )
        .drop_without_applying_deltas();
        out.expect("a frame")
    }

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn controls_of(page: &Page) -> Vec<Control> {
        let ctx = fresh();
        let _ = render(&ctx, page, Vec::new());
        render(&ctx, page, Vec::new())
            .controls
            .into_iter()
            .map(|(control, _)| control)
            .filter(|control| !matches!(control, Control::Nav(_)))
            .collect()
    }

    fn button(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// Clicks the point `at` picks out of the controls of the first frame.
    fn click(page: &Page, at: impl Fn(&[(Control, Rect)]) -> Pos2) -> Vec<Intent> {
        let ctx = fresh();
        let _ = render(&ctx, page, Vec::new());
        let first = render(&ctx, page, Vec::new());
        let pos = at(&first.controls);
        let events = vec![
            egui::Event::PointerMoved(pos),
            button(pos, true),
            button(pos, false),
        ];
        render(&ctx, page, events).intents
    }

    fn center(control: Control) -> impl Fn(&[(Control, Rect)]) -> Pos2 {
        move |controls| {
            controls
                .iter()
                .find(|(found, _)| *found == control)
                .unwrap_or_else(|| panic!("{control:?} was not drawn"))
                .1
                .center()
        }
    }

    fn cell(control: Control, columns: usize, index: usize) -> impl Fn(&[(Control, Rect)]) -> Pos2 {
        move |controls| {
            let grid = controls
                .iter()
                .find(|(found, _)| *found == control)
                .unwrap_or_else(|| panic!("{control:?} was not drawn"))
                .1;
            let metrics = Metrics::new(1.0);
            let gap = metrics.px(patmos_kit::space::XS);
            let height = metrics.px(patmos_kit::size::CONTROL);
            let width = (grid.width() - gap * (columns - 1) as f32) / columns as f32;
            let (column, row) = (index % columns, index / columns);
            Pos2::new(
                grid.left() + column as f32 * (width + gap) + width * 0.5,
                grid.top() + row as f32 * (height + gap) + height * 0.5,
            )
        }
    }

    /// The topic whose window draws `page`. The fit test uses that topic's size.
    fn topic_of(page: &Page) -> super::super::floating::Topic {
        use super::super::floating::Topic;
        match page {
            Page::Phone(_) => Topic::Phone,
            Page::Obs(_) => Topic::Obs,
            Page::Sound(_) => Topic::Sound,
            Page::Output(_) => Topic::Output,
            Page::Language(_) => Topic::Language,
            Page::Updates(_) => Topic::Updates,
            Page::Backup(_) => Topic::Backup,
            Page::Plugins(_) => Topic::Plugins,
            Page::Emet(_) => Topic::Emet,
            #[cfg(feature = "design")]
            Page::Draft(_) => Topic::Plugins,
        }
    }

    fn phone(on: bool) -> Page {
        Page::Phone(PhoneIn {
            on,
            status: phone_status(&tr(), on, 1),
            pairing_url: on.then(|| "http://192.168.0.5:7171/?pair=123456".to_owned()),
            qr: None,
            addresses: vec!["192.168.0.5".to_owned(), "10.0.0.7".to_owned()],
            chosen: Some(0),
            no_address: None,
            help: on,
            joined: None,
            paired: vec![PairedPhone {
                id: 7,
                name: "Celular da Ana".to_owned(),
                seen: "há 3 min".to_owned(),
            }],
        })
    }

    fn links(remote_on: bool) -> ObsLinks {
        let page = |label: &str, path: &str| LinkPage {
            label: label.to_owned(),
            url: format!("http://192.168.0.5:7171/obs/{path}?t=abc"),
            others: vec![format!("http://igreja:7171/obs/{path}?t=abc")],
        };
        ObsLinks {
            remote_on,
            has_link: true,
            pages: vec![page("Letra", "lyrics"), page("Mídia", "media")],
            keep_note: false,
            no_address: None,
            other: true,
        }
    }

    fn obs(can_test: bool, remote_on: bool) -> Page {
        Page::Obs(ObsIn {
            on: true,
            host: "192.168.0.20".to_owned(),
            port: "4455".to_owned(),
            password: "segredo".to_owned(),
            status: "Desligado".to_owned(),
            tone: Tone::Neutral,
            missing_input: Some("Patmos Vídeo".to_owned()),
            media_input: "Patmos Vídeo".to_owned(),
            scenes: vec!["Cena A".to_owned(), "Cena B".to_owned()],
            scene_during: "Cena A".to_owned(),
            scene_after: String::new(),
            can_test,
            links: links(remote_on),
        })
    }

    fn sound() -> Page {
        Page::Sound(SoundIn {
            devices: vec![
                DeviceChoice {
                    name: None,
                    label: "Padrão do sistema".to_owned(),
                },
                DeviceChoice {
                    name: Some("pulse/hdmi".to_owned()),
                    label: "HDMI".to_owned(),
                },
            ],
            selected: Some(0),
            loading: false,
            volume: 0.5,
            percent: 50,
            test: true,
            muted: false,
        })
    }

    #[test]
    fn the_phone_page_has_every_control_of_inventory_row_17_and_each_one_acts() {
        let on = controls_of(&phone(true));
        for control in [
            Control::PhoneSwitch,
            Control::PhoneHelp,
            Control::PhoneAddress,
            Control::PhoneRevoke(0),
        ] {
            assert!(on.contains(&control), "{control:?} missing in {on:?}");
        }
        assert_eq!(
            click(&phone(true), center(Control::PhoneSwitch)),
            [Intent::PhoneSwitch(false)]
        );
        assert_eq!(
            click(&phone(true), center(Control::PhoneHelp)),
            [Intent::PhoneHelp]
        );
        assert_eq!(
            click(&phone(true), cell(Control::PhoneAddress, 2, 1)),
            [Intent::PhoneAddress(1)]
        );
        assert_eq!(
            click(&phone(true), center(Control::PhoneRevoke(0))),
            [Intent::PhoneRevoke(7)]
        );

        let off = controls_of(&phone(false));
        assert!(off.contains(&Control::PhoneSwitch));
        assert!(
            !off.contains(&Control::PhoneHelp) && !off.contains(&Control::PhoneAddress),
            "the code and the addresses show only while the remote is on: {off:?}"
        );
        assert_eq!(
            click(&phone(false), center(Control::PhoneSwitch)),
            [Intent::PhoneSwitch(true)]
        );
    }

    #[test]
    fn the_obs_page_has_every_control_of_inventory_row_18_and_each_one_acts() {
        let page = obs(true, true);
        let shown = controls_of(&page);
        for control in [
            Control::ObsSwitch,
            Control::ObsHost,
            Control::ObsPort,
            Control::ObsPassword,
            Control::ObsMediaInput,
            Control::ObsSceneDuring,
            Control::ObsSceneAfter,
            Control::ObsTest,
            Control::ObsLink,
            Control::ObsOtherAddress,
            Control::ObsCopy(0),
            Control::ObsCopy(1),
            Control::ObsCopy(2),
            Control::ObsCopy(3),
        ] {
            assert!(shown.contains(&control), "{control:?} missing in {shown:?}");
        }
        assert_eq!(
            click(&page, center(Control::ObsSwitch)),
            [Intent::ObsSwitch(false), Intent::ObsCommit]
        );
        // "Desligada", "Cena A", "Cena B": the third button is "Cena B".
        assert_eq!(
            click(&page, cell(Control::ObsSceneDuring, 2, 2)),
            [
                Intent::ObsSceneDuring("Cena B".to_owned()),
                Intent::ObsCommit
            ]
        );
        assert_eq!(
            click(&page, cell(Control::ObsSceneAfter, 2, 0)),
            [Intent::ObsSceneAfter(String::new()), Intent::ObsCommit]
        );
        assert_eq!(click(&page, center(Control::ObsTest)), [Intent::ObsTest]);
        assert_eq!(click(&page, center(Control::ObsLink)), [Intent::ObsLink]);
        assert_eq!(
            click(&page, center(Control::ObsCopy(1))),
            [Intent::Copy(
                "http://192.168.0.5:7171/obs/media?t=abc".to_owned()
            )]
        );
        assert!(
            click(&obs(false, true), center(Control::ObsTest)).is_empty(),
            "no video media: the test button is dimmed"
        );

        let off = obs(true, false);
        let shown = controls_of(&off);
        assert!(shown.contains(&Control::ObsRemoteOn) && !shown.contains(&Control::ObsLink));
        assert_eq!(
            click(&off, center(Control::ObsRemoteOn)),
            [Intent::ObsRemoteOn]
        );
    }

    #[test]
    fn typing_in_an_obs_field_edits_a_draft_and_leaving_it_commits() {
        let page = obs(true, true);
        let ctx = fresh();
        let _ = render(&ctx, &page, Vec::new());
        let first = render(&ctx, &page, Vec::new());
        let host = center(Control::ObsHost)(&first.controls);
        let events = vec![
            egui::Event::PointerMoved(host),
            button(host, true),
            button(host, false),
        ];
        let _ = render(&ctx, &page, events);
        let typed = render(&ctx, &page, vec![egui::Event::Text("7".into())]);
        assert!(
            typed
                .intents
                .iter()
                .any(|intent| matches!(intent, Intent::ObsHost(text) if text.contains('7'))),
            "{:?}",
            typed.intents
        );
        let port = center(Control::ObsPort)(&first.controls);
        let events = vec![
            egui::Event::PointerMoved(port),
            button(port, true),
            button(port, false),
        ];
        let left = render(&ctx, &page, events);
        assert!(
            left.intents.contains(&Intent::ObsCommit),
            "focus left the host field: {:?}",
            left.intents
        );
    }

    #[test]
    fn the_sound_page_has_the_device_the_volume_and_mute() {
        let page = sound();
        let shown = controls_of(&page);
        for control in [
            Control::SoundDevice,
            Control::SoundVolume,
            Control::SoundMute,
        ] {
            assert!(shown.contains(&control), "{control:?} missing");
        }
        assert_eq!(
            click(&page, cell(Control::SoundDevice, 1, 1)),
            [Intent::SoundDevice(Some("pulse/hdmi".to_owned()))]
        );
        assert_eq!(
            click(&page, cell(Control::SoundDevice, 1, 0)),
            [Intent::SoundDevice(None)]
        );
        assert_eq!(
            click(&page, center(Control::SoundMute)),
            [Intent::SoundMute(true)]
        );
        let volume = click(&page, center(Control::SoundVolume));
        match volume.as_slice() {
            [Intent::SoundVolume(fraction)] => {
                assert!((fraction - 0.5).abs() < 0.05, "{fraction}");
            }
            other => panic!("{other:?}"),
        }
    }

    fn screen(name: &str, width: u32, height: u32) -> OutputScreen {
        OutputScreen {
            name: name.to_owned(),
            width,
            height,
        }
    }

    fn output_page(windowed: bool, output_open: bool, test_on: bool) -> Page {
        Page::Output(OutputIn {
            windowed,
            monitor: 1,
            lyric_fade_ms: 180,
            lyric_smooth: true,
            screens: vec![
                screen("Tela principal", 1920, 1080),
                screen("Projetor", 1920, 1080),
            ],
            test_on,
            output_open,
            program_only: false,
            resume_live: false,
        })
    }

    #[test]
    fn the_output_page_picks_a_monitor_and_says_so_when_windowed() {
        let fullscreen = output_page(false, true, false);
        let fullscreen_controls = controls_of(&fullscreen);
        assert!(fullscreen_controls.contains(&Control::OutputScreen(1)));
        assert!(fullscreen_controls.contains(&Control::LyricFade));
        assert!(fullscreen_controls.contains(&Control::LyricSlider));
        assert_eq!(
            click(&fullscreen, center(Control::OutputScreen(0))),
            [Intent::OutputMonitor(0)]
        );
        let windowed = output_page(true, true, false);
        let windowed_controls = controls_of(&windowed);
        assert!(
            windowed_controls.contains(&Control::LyricFade),
            "the lyric fade stays editable when the output is windowed"
        );
        assert!(
            !windowed_controls.contains(&Control::OutputScreen(0)),
            "with --windowed there is no monitor to choose"
        );
    }

    #[test]
    fn the_smooth_lyric_switch_asks_for_the_other_state() {
        let page = output_page(false, true, false);
        assert_eq!(
            click(&page, center(Control::LyricSmooth)),
            [Intent::LyricSmooth(false)]
        );
        let Page::Output(mut off) = page else {
            unreachable!("output_page builds the output page")
        };
        off.lyric_smooth = false;
        assert_eq!(
            click(&Page::Output(off), center(Control::LyricSmooth)),
            [Intent::LyricSmooth(true)]
        );
    }

    #[test]
    fn the_resume_switch_asks_for_the_other_state() {
        let page = output_page(false, true, false);
        assert_eq!(
            click(&page, center(Control::ResumeLive)),
            [Intent::ResumeLive(true)]
        );
        let Page::Output(mut on) = page else {
            unreachable!("output_page builds the output page")
        };
        on.resume_live = true;
        assert_eq!(
            click(&Page::Output(on), center(Control::ResumeLive)),
            [Intent::ResumeLive(false)]
        );
    }

    #[test]
    fn the_test_pattern_toggle_gives_its_intent_and_is_off_without_an_output() {
        let open = output_page(false, true, false);
        assert_eq!(
            click(&open, center(Control::OutputTest)),
            [Intent::OutputTest(true)]
        );
        let on = output_page(false, true, true);
        assert_eq!(
            click(&on, center(Control::OutputTest)),
            [Intent::OutputTest(false)]
        );
        let closed = output_page(false, false, false);
        assert!(
            click(&closed, center(Control::OutputTest)).is_empty(),
            "no output window: the test button is dimmed"
        );
    }

    #[test]
    fn the_updates_page_reveals_the_log_file_when_there_is_one() {
        let mut page = updates(UpdateState::Idle);
        assert_eq!(
            click(&page, center(Control::RevealLog)),
            [Intent::RevealLog]
        );
        if let Page::Updates(updates) = &mut page {
            updates.has_log = false;
        }
        assert!(!controls_of(&page).contains(&Control::RevealLog));
    }

    #[test]
    fn the_settings_list_has_no_diagnostics_row() {
        assert!(
            Row::ALL
                .iter()
                .all(|row| row.label_id() != "floating-diagnostics")
        );
        assert_eq!(Row::ALL.last(), Some(&Row::Backup));
    }
    fn updates(state: UpdateState) -> Page {
        Page::Updates(UpdatesIn {
            current: "0.4.0".to_owned(),
            state,
            check_on_open: true,
            has_log: true,
        })
    }

    fn available(installable: bool) -> UpdateState {
        UpdateState::Available {
            version: "0.4.1".to_owned(),
            notes: "Corrige a tela de saída.".to_owned(),
            installable,
        }
    }

    #[test]
    fn the_language_page_offers_both_languages() {
        let page = Page::Language(LanguageIn {
            selected: 0,
            restart: false,
        });
        assert_eq!(
            click(&page, cell(Control::Language, 2, 1)),
            [Intent::Language(1)]
        );
    }

    #[test]
    fn the_updates_page_offers_what_each_state_allows() {
        let check = Control::UpdatesCheck;
        let auto = Control::UpdatesCheckOnOpen;
        let cases = [
            (UpdateState::Idle, vec![check, auto]),
            (UpdateState::UpToDate, vec![check, auto]),
            (
                UpdateState::Failed(UpdateProblem::NotFound),
                vec![check, auto],
            ),
            (UpdateState::Checking, vec![auto]),
            (UpdateState::Downloading { percent: Some(40) }, vec![auto]),
            (UpdateState::Downloading { percent: None }, vec![auto]),
            (available(true), vec![check, Control::UpdatesInstall, auto]),
            (
                available(false),
                vec![check, Control::UpdatesOpenPage, auto],
            ),
            (
                UpdateState::Confirming {
                    version: "0.4.1".to_owned(),
                },
                vec![check, Control::UpdatesConfirm, Control::UpdatesCancel, auto],
            ),
            (
                UpdateState::Ready,
                vec![check, Control::UpdatesInstallNow, auto],
            ),
        ];
        for (state, expected) in cases {
            let name = format!("{state:?}");
            let mut expected = expected;
            expected.push(Control::RevealLog);
            assert_eq!(controls_of(&updates(state)), expected, "{name}");
        }
    }

    #[test]
    fn each_updates_button_sends_its_intent() {
        let pairs = [
            (
                UpdateState::Idle,
                Control::UpdatesCheck,
                Intent::UpdatesCheck,
            ),
            (
                available(true),
                Control::UpdatesInstall,
                Intent::UpdatesInstall,
            ),
            (
                available(false),
                Control::UpdatesOpenPage,
                Intent::UpdatesOpenPage,
            ),
            (
                UpdateState::Confirming {
                    version: "0.4.1".to_owned(),
                },
                Control::UpdatesConfirm,
                Intent::UpdatesConfirm,
            ),
            (
                UpdateState::Confirming {
                    version: "0.4.1".to_owned(),
                },
                Control::UpdatesCancel,
                Intent::UpdatesCancel,
            ),
            (
                UpdateState::Ready,
                Control::UpdatesInstallNow,
                Intent::UpdatesInstallNow,
            ),
            (
                UpdateState::Idle,
                Control::UpdatesCheckOnOpen,
                Intent::UpdatesCheckOnOpen(false),
            ),
        ];
        for (state, control, intent) in pairs {
            let name = format!("{control:?}");
            assert_eq!(click(&updates(state), center(control)), [intent], "{name}");
        }
    }

    fn plugins_export() -> Page {
        let mut page = plugins(true);
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        inner.export = ExportNote::Failed("plugins-export-no-ffmpeg");
        inner.export_card = None;
        page
    }

    fn color(hex: &str) -> Color32 {
        super::super::fundo_color(hex)
    }

    /// Six looks, the first live (when `on`) and selected.
    fn plugins(on: bool) -> Page {
        let names = [
            "Raios de luz",
            "Aurora",
            "Brasas",
            "Seda",
            "Nuvens",
            "Malha",
        ];
        let tiles = names
            .iter()
            .enumerate()
            .map(|(index, name)| super::super::FundoTile {
                id: index as u64 + 1,
                name: (*name).to_owned(),
                favorite: index == 2,
                live: on && index == 0,
                selected: index == 0,
                picture: super::super::FundoPicture::Stand {
                    field: color("#05081a"),
                    light: color("#3b6cff"),
                },
            })
            .collect();
        let swatches = |list: &[patmos_backdrop::Swatch]| {
            (
                list.iter().map(|s| color(s.hex)).collect::<Vec<_>>(),
                list.iter().map(|s| s.pt.to_owned()).collect::<Vec<_>>(),
            )
        };
        let (fields, field_names) = swatches(&patmos_backdrop::FIELDS);
        let (lights, light_names) = swatches(&patmos_backdrop::LIGHTS);
        Page::Plugins(Box::new(PluginsIn {
            on,
            live_name: on.then(|| "Raios de luz".to_owned()),
            filter: 0,
            filters: [
                "Todos",
                "Favoritos",
                "Marinho",
                "Azul",
                "Dourado",
                "Verde",
                "Violeta",
                "Neutro",
            ]
            .map(str::to_owned)
            .to_vec(),
            tiles,
            preview: super::super::FundoPicture::Stand {
                field: color("#05081a"),
                light: color("#3b6cff"),
            },
            quick: super::super::FundoQuick {
                title: "Raios de luz".to_owned(),
                field: Some(0),
                light: Some(0),
                changed: false,
                live_unchanged: on,
            },
            editor: None,
            modelos: None,
            in_sheet: false,
            fields,
            field_names,
            lights,
            light_names,
            scheme: None,
            export: ExportNote::Idle,
            export_card: None,
            other: None,
            picker: None,
            delete: None,
            menu: None,
        }))
    }

    fn plugins_editor() -> Page {
        let mut page = plugins(true);
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        inner.editor = Some(super::super::FundoEditor {
            sets: (0..5)
                .map(|index| super::super::FundoColours {
                    index: Some(index),
                    name: format!("Cores {index}"),
                    on: index == 0,
                    picture: super::super::FundoPicture::Stand {
                        field: color("#001b37"),
                        light: color("#d48c64"),
                    },
                })
                .collect(),
            locks: [false, true, false],
            saved: true,
            featured: (0..4)
                .map(|index| super::super::FundoFeatured {
                    index: 20 + index,
                    name: format!("Modelo {index}"),
                    picture: super::super::FundoPicture::Stand {
                        field: color("#001b37"),
                        light: color("#d48c64"),
                    },
                })
                .collect(),
            title: "Raios de luz · roxo".to_owned(),
            scenes: vec![
                "Aurora".to_owned(),
                "Nuvens".to_owned(),
                "Raios de luz".to_owned(),
            ],
            movements: vec![2, 0],
            chosen_movement: 0,
            amount: 1.0,
            zoom: 1.0,
            seed: 0.0,
            hue: 0.0,
            sat: 1.0,
            layer_speed: 1,
            brightness: 0.6,
            loop_seconds: 16.0,
            bpm: String::new(),
            beats: String::new(),
            vignette: 0.35,
            grain: 1.5,
            tab: 0,
            lyrics: false,
            output_size: None,
            template: patmos_core::Template::standard(),
            name: "Raios de luz · roxo".to_owned(),
            live: true,
            can_overwrite: true,
            can_undo: false,
            starts: (0..3)
                .map(|scene| super::super::FundoStyle {
                    scene,
                    name: format!("Cena {scene}"),
                    on: scene == 2,
                    picture: super::super::FundoPicture::Stand {
                        field: color("#001b37"),
                        light: color("#d48c64"),
                    },
                })
                .collect(),
            name_edit: None,
            colours: ["#001b37", "#1d5f8a", "#d48c64", "#ec9c6c"].map(color),
            colour_name: "Suas cores".to_owned(),
            style_name: "Raios de luz".to_owned(),
        });
        page
    }

    fn plugins_editor_tab(tab: usize) -> Page {
        let mut page = plugins_editor();
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        inner.editor.as_mut().expect("editor").tab = tab;
        page
    }

    fn plugins_editor_modelos() -> Page {
        let mut page = plugins_editor();
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        inner.modelos = Some(super::super::FundoModelos {
            looks: (0..8)
                .map(|index| super::super::FundoModelo {
                    index,
                    name: format!("Modelo {index}"),
                    picture: super::super::FundoPicture::Stand {
                        field: color("#001b37"),
                        light: color("#d48c64"),
                    },
                })
                .collect(),
            search: String::new(),
            keep_colours: false,
        });
        page
    }

    fn rect_of(page: &Page, control: Control) -> Rect {
        let ctx = fresh();
        let _ = render(&ctx, page, Vec::new());
        render(&ctx, page, Vec::new())
            .controls
            .into_iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
    }

    #[test]
    fn a_click_on_a_tile_puts_it_live_and_desligar_turns_the_layer_off() {
        let on = plugins(true);
        assert_eq!(
            click(&on, center(Control::BackdropTile(3))),
            [Intent::BackdropTile(3)]
        );
        assert_eq!(
            click(&on, center(Control::BackdropOff)),
            [Intent::BackdropOff]
        );
        let off = plugins(false);
        assert_eq!(click(&off, center(Control::BackdropOff)), []);
        assert_eq!(
            click(&on, center(Control::BackdropNew)),
            [Intent::BackdropNew]
        );
        let filter = |controls: &[(Control, Rect)]| {
            let row = controls
                .iter()
                .find(|(found, _)| *found == Control::BackdropFilter)
                .expect("filter")
                .1;
            let control = Metrics::new(1.0).px(patmos_kit::size::CONTROL);
            let columns = if row.height() > control * 1.5 { 4 } else { 8 };
            let cell_w = row.width() / columns as f32;
            Pos2::new(row.left() + cell_w * 1.5, row.top() + control * 0.5)
        };
        assert_eq!(click(&on, filter), [Intent::BackdropFilter(1)]);
    }

    #[test]
    fn a_tiles_rectangle_is_the_same_live_selected_or_neither() {
        let on = plugins(true);
        let off = plugins(false);
        assert_eq!(
            rect_of(&on, Control::BackdropTile(1)),
            rect_of(&off, Control::BackdropTile(1))
        );
        let first = rect_of(&on, Control::BackdropTile(1));
        let second = rect_of(&on, Control::BackdropTile(2));
        assert_eq!(first.size(), second.size());
        // Beside the sidebar the grid is narrower; neighbours still share a row.
        assert_eq!(first.top(), second.top());
    }

    #[test]
    fn usar_agora_waits_for_a_change_on_the_live_look_and_swatches_ask_for_one() {
        let on = plugins(true);
        assert_eq!(click(&on, center(Control::BackdropUse)), []);
        let off = plugins(false);
        assert_eq!(
            click(&off, center(Control::BackdropUse)),
            [Intent::BackdropUse]
        );
        let first_light = |controls: &[(Control, Rect)]| {
            let row = controls
                .iter()
                .find(|(found, _)| *found == Control::BackdropLights)
                .expect("lights")
                .1;
            let side = Metrics::new(1.0).px(patmos_kit::SWATCH);
            let gap = Metrics::new(1.0).space(patmos_kit::space::MD);
            Pos2::new(row.left() + (side + gap) * 3.0 + side * 0.5, row.center().y)
        };
        assert_eq!(
            click(&on, first_light),
            [Intent::BackdropSwatch(crate::backdrop::Slot::Light, 3)]
        );
        assert_eq!(
            click(&on, center(Control::BackdropMore)),
            [Intent::BackdropEdit(None)]
        );
    }

    #[test]
    fn the_editor_adds_and_removes_movements_up_to_three() {
        let mut page = plugins_editor();
        if let Page::Plugins(inner) = &mut page {
            inner.editor.as_mut().expect("editor").tab = 4;
        }
        let shown = controls_of(&page);
        assert!(
            !shown.contains(&Control::BackdropMovementRemove(0)),
            "the first movement always stays"
        );
        assert_eq!(
            click(&page, center(Control::BackdropMovementRemove(1))),
            [Intent::BackdropRemoveMovement(1)]
        );
        assert_eq!(
            click(&page, center(Control::BackdropAddMovement)),
            [Intent::BackdropAddMovement]
        );
        assert!(!shown.contains(&Control::BackdropMovement(2)));

        let mut full = plugins_editor();
        let Page::Plugins(inner) = &mut full else {
            unreachable!("plugins");
        };
        inner.editor.as_mut().expect("editor").tab = 4;
        inner.editor.as_mut().expect("editor").movements = vec![2, 0, 1];
        let rects = |page: &Page| {
            let ctx = fresh();
            let _ = render(&ctx, page, Vec::new());
            let out = render(&ctx, page, Vec::new()).controls;
            [
                Control::BackdropMovement(0),
                Control::BackdropAddMovement,
                Control::BackdropTabs,
            ]
            .map(|control| out.iter().find(|(c, _)| *c == control).expect("shown").1)
        };
        assert_eq!(rects(&page), rects(&full), "the rows keep their places");
        assert!(
            click(&full, center(Control::BackdropAddMovement)).is_empty(),
            "a fourth is refused"
        );
        assert!(controls_of(&full).contains(&Control::BackdropMovementRemove(2)));
    }

    #[test]
    fn choosing_another_movement_does_not_move_any_rectangle() {
        let layers = |chosen: usize, amount: f32| {
            let mut page = plugins_editor_tab(4);
            let Page::Plugins(inner) = &mut page else {
                unreachable!("plugins");
            };
            let editor = inner.editor.as_mut().expect("editor");
            editor.movements = vec![2, 0, 1];
            editor.chosen_movement = chosen;
            editor.amount = amount;
            page
        };
        let first = layers(0, 1.0);
        let second = layers(1, 0.45);
        let rects = |page: &Page| {
            let ctx = fresh();
            let _ = render(&ctx, page, Vec::new());
            render(&ctx, page, Vec::new()).controls
        };
        let a = rects(&first);
        let b = rects(&second);
        for control in [
            Control::BackdropMovement(0),
            Control::BackdropMovement(1),
            Control::BackdropMovement(2),
            Control::BackdropAddMovement,
            Control::BackdropLayerAmount,
            Control::BackdropLayerZoom,
            Control::BackdropLayerSeed,
            Control::BackdropLayerHue,
            Control::BackdropLayerSat,
            Control::BackdropLayerSpeed,
            Control::BackdropTabs,
            Control::BackdropPreview,
        ] {
            let left = a
                .iter()
                .find(|(found, _)| *found == control)
                .unwrap_or_else(|| panic!("{control:?} missing on the base"))
                .1;
            let right = b
                .iter()
                .find(|(found, _)| *found == control)
                .unwrap_or_else(|| panic!("{control:?} missing on the overlay"))
                .1;
            assert_eq!(
                left, right,
                "{control:?} moved when the chosen movement changed"
            );
        }
        assert_eq!(
            click(&second, center(Control::BackdropMovement(0))),
            [Intent::BackdropChooseMovement(0)]
        );
        for control in [
            Control::BackdropPrev,
            Control::BackdropLayerScene,
            Control::BackdropNext,
        ] {
            let left = a
                .iter()
                .find(|(found, _)| *found == control)
                .unwrap_or_else(|| panic!("{control:?} missing on the base"))
                .1;
            let right = b
                .iter()
                .find(|(found, _)| *found == control)
                .unwrap_or_else(|| panic!("{control:?} missing on the overlay"))
                .1;
            assert_eq!(
                left, right,
                "{control:?} moved when the chosen movement changed"
            );
        }
    }

    #[test]
    fn camadas_scene_picker_changes_the_chosen_overlay() {
        let mut page = plugins_editor_tab(4);
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        let editor = inner.editor.as_mut().expect("editor");
        editor.chosen_movement = 1;
        editor.movements = vec![2, 0];
        let scene_count = editor.scenes.len();
        assert_eq!(
            click(&page, center(Control::BackdropNext)),
            [Intent::BackdropMovement { index: 1, scene: 1 }]
        );
        assert_eq!(
            click(&page, center(Control::BackdropPrev)),
            [Intent::BackdropMovement { index: 1, scene: 2 }]
        );
        let shown = controls_of(&page);
        assert!(shown.contains(&Control::BackdropLayerScene));
        assert_eq!(scene_count, 3, "the picker still offers every scene");
    }

    #[test]
    fn a_look_with_five_movements_lists_them_all_and_can_remove_the_extras() {
        let mut page = plugins_editor_tab(4);
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        let editor = inner.editor.as_mut().expect("editor");
        editor.scenes = (0..8).map(|i| format!("Cena {i}")).collect();
        editor.movements = vec![0, 1, 2, 3, 4];
        let shown = controls_of(&page);
        for index in 0..5 {
            assert!(
                shown.contains(&Control::BackdropMovement(index)),
                "movement {index} missing"
            );
        }
        for index in 1..5 {
            assert!(shown.contains(&Control::BackdropMovementRemove(index)));
        }
        assert_eq!(
            click(&page, center(Control::BackdropMovementRemove(4))),
            [Intent::BackdropRemoveMovement(4)]
        );
        assert!(
            click(&page, center(Control::BackdropAddMovement)).is_empty(),
            "adding stays off while five movements are listed"
        );
    }

    #[test]
    fn the_editor_goes_back_saves_and_puts_live() {
        let page = plugins_editor();
        let shown = controls_of(&page);
        for control in [
            Control::BackdropStyle(0),
            Control::BackdropColourBar,
            Control::BackdropBrightness,
            Control::BackdropSpeed,
            Control::BackdropSettings,
            Control::BackdropNameEdit,
        ] {
            assert!(shown.contains(&control), "{control:?}");
        }
        assert!(
            !shown.contains(&Control::BackdropTile(1)),
            "the grid gives way"
        );
        assert!(
            !shown.contains(&Control::BackdropExport),
            "the first screen does not export"
        );
        for (control, intent) in [
            (Control::BackdropBack, Intent::BackdropBack),
            (Control::BackdropSave, Intent::BackdropSave),
            (Control::BackdropSaveNew, Intent::BackdropSaveNew),
            (Control::BackdropEditorUse, Intent::BackdropEditorUse),
            (Control::BackdropModelos, Intent::BackdropModelos),
            (Control::BackdropNameEdit, Intent::BackdropNameEdit(true)),
            (Control::BackdropColourBar, Intent::BackdropTab(1)),
            (Control::BackdropSettings, Intent::BackdropTab(2)),
            (
                Control::BackdropStyle(0),
                Intent::BackdropMovement { index: 0, scene: 0 },
            ),
        ] {
            assert_eq!(click(&page, center(control)), [intent], "{control:?}");
        }
        let settings = plugins_editor_tab(2);
        let shown = controls_of(&settings);
        for control in [
            Control::BackdropTabs,
            Control::BackdropVignette,
            Control::BackdropGrain,
            Control::BackdropDone,
        ] {
            assert!(shown.contains(&control), "{control:?}");
        }
        assert_eq!(
            click(&settings, center(Control::BackdropExport)),
            [Intent::BackdropExport(None)]
        );
        assert_eq!(
            click(&settings, center(Control::BackdropTap)),
            [Intent::BackdropTap]
        );
        assert_eq!(
            click(&settings, center(Control::BackdropLock(0))),
            [Intent::BackdropLock(0, true)]
        );
        assert_eq!(
            click(&settings, center(Control::BackdropLock(1))),
            [Intent::BackdropLock(1, false)]
        );
        assert_eq!(
            click(&settings, center(Control::BackdropDone)),
            [Intent::BackdropTab(0)]
        );
        let mut naming = plugins_editor_tab(2);
        if let Page::Plugins(inner) = &mut naming {
            inner.editor.as_mut().expect("editor").name_edit = Some("Noite".to_owned());
        }
        assert_eq!(
            click(&naming, center(Control::BackdropNameSave)),
            [
                Intent::BackdropName("Noite".to_owned()),
                Intent::BackdropNameEdit(false)
            ]
        );
        assert_eq!(
            click(&naming, center(Control::BackdropNameCancel)),
            [Intent::BackdropNameEdit(false)]
        );
        let first = plugins_editor();
        assert_eq!(
            click(&first, center(Control::BackdropScheme(2))),
            [Intent::BackdropScheme(2)]
        );
        assert_eq!(
            click(&first, center(Control::BackdropModelo(20))),
            [Intent::BackdropApplyModelo(20)]
        );
        let modelos = plugins_editor_modelos();
        let shown = controls_of(&modelos);
        assert!(
            !shown.contains(&Control::BackdropModelo(20)),
            "the offer under the preview leaves while every look is listed"
        );
        assert!(shown.contains(&Control::BackdropModelosSearch));
        assert!(
            click(&modelos, center(Control::BackdropModelosBack))
                .contains(&Intent::BackdropModelosBack)
        );
        assert!(shown.contains(&Control::BackdropKeepColours));
        assert!(shown.contains(&Control::BackdropModelo(0)));
        assert!(
            !shown.contains(&Control::BackdropTabs),
            "Modelos replaces the editor body"
        );
        let applied = click(&modelos, center(Control::BackdropModelo(0)));
        assert!(
            applied.contains(&Intent::BackdropApplyModelo(0)),
            "{applied:?}"
        );
        let kept = click(&modelos, center(Control::BackdropKeepColours));
        assert!(
            kept.contains(&Intent::BackdropKeepColours(true)),
            "{kept:?}"
        );
        let mut open = plugins_editor();
        if let Page::Plugins(inner) = &mut open {
            inner.export_card = Some(super::super::FundoExportCard {
                size: 0,
                fps: 0,
                format: 0,
                projector: true,
            });
        }
        assert_eq!(
            click(&open, center(Control::BackdropExportGo)),
            [Intent::BackdropExportGo]
        );
        assert_eq!(
            click(&open, center(Control::BackdropExportCancel)),
            [Intent::BackdropExportCancel]
        );
    }

    #[test]
    fn undo_is_dimmed_until_there_is_something_to_take_back() {
        let mut page = plugins_editor_modelos();
        let undo = Intent::BackdropUndo;
        assert!(!click(&page, center(Control::BackdropUndo)).contains(&undo));
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        inner.editor.as_mut().expect("editor").can_undo = true;
        assert!(click(&page, center(Control::BackdropUndo)).contains(&undo));
    }

    fn export_open(projector: bool) -> Page {
        let mut page = plugins_editor();
        if let Page::Plugins(inner) = &mut page {
            inner.export_card = Some(super::super::FundoExportCard {
                size: 0,
                fps: 0,
                format: 0,
                projector,
            });
        }
        page
    }

    fn size_cell(index: usize) -> impl Fn(&[(Control, Rect)]) -> Pos2 {
        move |controls| {
            let grid = controls
                .iter()
                .find(|(found, _)| *found == Control::BackdropExportSize)
                .unwrap_or_else(|| panic!("the size control was not drawn"))
                .1;
            let columns = 3;
            let height = Metrics::new(1.0).px(patmos_kit::size::CONTROL);
            let width = grid.width() / columns as f32;
            let (column, row) = (index % columns, index / columns);
            Pos2::new(
                grid.left() + column as f32 * width + width * 0.5,
                grid.top() + row as f32 * height + height * 0.5,
            )
        }
    }

    #[test]
    fn the_export_card_offers_every_named_size() {
        let page = export_open(true);
        let rect = rect_of(&page, Control::BackdropExportSize);
        let row = Metrics::new(1.0).px(patmos_kit::size::CONTROL);
        assert!(
            (rect.height() - row * 2.0).abs() < 0.5,
            "six sizes sit in two rows, got {}",
            rect.height()
        );
        assert_eq!(
            click(&page, size_cell(3)),
            [Intent::BackdropExportSize(3)],
            "5760×1200"
        );
        assert_eq!(
            click(&page, size_cell(4)),
            [Intent::BackdropExportSize(4)],
            "1080×1920"
        );
        assert_eq!(
            click(&page, size_cell(5)),
            [Intent::BackdropExportSize(5)],
            "Projetor"
        );
    }

    #[test]
    fn projetor_is_dimmed_when_no_projector_is_open() {
        let open = export_open(true);
        let closed = export_open(false);
        assert_eq!(
            rect_of(&open, Control::BackdropExportSize),
            rect_of(&closed, Control::BackdropExportSize),
            "Projetor keeps its rectangle"
        );
        assert_eq!(
            click(&closed, size_cell(5)),
            [],
            "Projetor is not clickable with none open"
        );
        assert_eq!(
            click(&closed, size_cell(3)),
            [Intent::BackdropExportSize(3)],
            "the other sizes stay live"
        );
    }

    #[test]
    fn the_editor_chrome_keeps_its_rectangles_on_every_tab() {
        let chrome = |tab: usize| {
            let page = plugins_editor_tab(tab);
            let ctx = fresh();
            let _ = render(&ctx, &page, Vec::new());
            let out = render(&ctx, &page, Vec::new()).controls;
            [
                Control::BackdropPreview,
                Control::BackdropTabs,
                Control::BackdropExport,
                Control::BackdropSaveNew,
                Control::BackdropSave,
                Control::BackdropEditorUse,
            ]
            .map(|control| {
                out.iter()
                    .find(|(found, _)| *found == control)
                    .unwrap_or_else(|| panic!("{control:?} on tab {tab}"))
                    .1
            })
        };
        let settings = chrome(2);
        assert_eq!(chrome(3), settings, "Cores moved the chrome");
        assert_eq!(chrome(4), settings, "Camadas moved the chrome");
    }

    fn editor_with_output(size: Option<[u32; 2]>) -> Page {
        let mut page = plugins_editor();
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        inner.in_sheet = true;
        inner.editor.as_mut().expect("editor").output_size = size;
        page
    }

    fn sheet_controls(page: &Page, size: Vec2) -> Vec<(Control, Rect)> {
        use super::super::shell::{Slot, body_of};
        let (rect, metrics) = body_of(size, Slot::SheetWide);
        let tr = Tr::new("pt-BR");
        let Page::Plugins(page) = page else {
            unreachable!("plugins");
        };
        let ctx = fresh();
        let mut out = Out {
            intents: Vec::new(),
            controls: Vec::new(),
        };
        for _ in 0..2 {
            out = Out {
                intents: Vec::new(),
                controls: Vec::new(),
            };
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| {
                    super::super::fundo::body(ui, rect, metrics, &tr, page, &mut out);
                },
            )
            .drop_without_applying_deltas();
        }
        out.controls
    }

    fn control_rect(controls: &[(Control, Rect)], control: Control) -> Rect {
        controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
    }

    fn other_rects(controls: &[(Control, Rect)]) -> Vec<(Control, Rect)> {
        controls
            .iter()
            .copied()
            .filter(|(control, _)| *control != Control::BackdropPreview)
            .collect()
    }

    #[test]
    fn the_preview_takes_the_projector_shape_inside_one_reserved_area() {
        let window = Vec2::new(1280.0, 680.0);
        let none = sheet_controls(&editor_with_output(None), window);
        let wide = sheet_controls(&editor_with_output(Some([1920, 1080])), window);
        let ten = sheet_controls(&editor_with_output(Some([1920, 1200])), window);
        let strip = sheet_controls(&editor_with_output(Some([5760, 1200])), window);
        let preview =
            |controls: &[(Control, Rect)]| control_rect(controls, Control::BackdropPreview);
        let aspect = |rect: Rect| rect.width() / rect.height();
        assert!(
            (aspect(preview(&none)) - 16.0 / 9.0).abs() < 0.02,
            "no projector: {}",
            aspect(preview(&none))
        );
        assert!(
            (aspect(preview(&wide)) - 16.0 / 9.0).abs() < 0.02,
            "16:9 projector: {}",
            aspect(preview(&wide))
        );
        assert!(
            (aspect(preview(&ten)) - 16.0 / 10.0).abs() < 0.02,
            "16:10 projector: {}",
            aspect(preview(&ten))
        );
        assert!(
            (aspect(preview(&strip)) - 5760.0 / 1200.0).abs() < 0.05,
            "5760×1200 projector: {}",
            aspect(preview(&strip))
        );
        let reserved = preview(&none);
        for (name, controls) in [("16:10", &ten), ("5760×1200", &strip)] {
            let picture = preview(controls);
            assert!(
                reserved.contains_rect(picture),
                "{name} picture {picture:?} left the reserved area {reserved:?}"
            );
            assert_eq!(
                other_rects(controls),
                other_rects(&none),
                "{name} moved a control"
            );
        }
        assert_eq!(other_rects(&wide), other_rects(&none));
    }

    #[test]
    fn the_lyrics_switch_changes_only_the_preview() {
        let window = Vec2::new(1280.0, 680.0);
        let off = editor_with_output(None);
        let mut on = editor_with_output(None);
        if let Page::Plugins(inner) = &mut on {
            inner.editor.as_mut().expect("editor").lyrics = true;
        }
        let off_controls = sheet_controls(&off, window);
        let on_controls = sheet_controls(&on, window);
        assert_eq!(off_controls, on_controls, "the switch moved a control");
        assert_eq!(
            click(&plugins_editor(), center(Control::BackdropLyrics)),
            [Intent::BackdropLyrics(true)]
        );
        let tr = Tr::new("pt-BR");
        let sample = format!(
            "{}\n{}",
            tr.t("fundo-preview-sample"),
            tr.t("fundo-preview-sample-more")
        );
        if let Page::Plugins(inner) = &mut on {
            inner.editor.as_mut().expect("editor").template.uppercase = true;
        }
        let painted = |page: &Page| {
            use super::super::shell::{Slot, body_of};
            let (rect, metrics) = body_of(window, Slot::SheetWide);
            let tr = Tr::new("pt-BR");
            let Page::Plugins(page) = page else {
                unreachable!("plugins");
            };
            let ctx = fresh();
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, window)),
                    ..Default::default()
                },
                |ui| {
                    let mut out = Out {
                        intents: Vec::new(),
                        controls: Vec::new(),
                    };
                    super::super::fundo::body(ui, rect, metrics, &tr, page, &mut out);
                },
            );
            let mut galleys = Vec::new();
            fn collect(shape: &egui::Shape, found: &mut Vec<(String, usize)>) {
                match shape {
                    egui::Shape::Text(text) => {
                        found.push((text.galley.text().to_owned(), text.galley.rows.len()));
                    }
                    egui::Shape::Vec(shapes) => {
                        shapes.iter().for_each(|shape| collect(shape, found));
                    }
                    _ => {}
                }
            }
            for clipped in &output.shapes {
                collect(&clipped.shape, &mut galleys);
            }
            output.drop_without_applying_deltas();
            galleys
        };
        let compact =
            |text: &str| -> String { text.chars().filter(|c| !c.is_whitespace()).collect() };
        let want = compact(&sample.to_uppercase());
        let off_words = painted(&off);
        let on_words = painted(&on);
        assert!(
            off_words
                .iter()
                .all(|(text, _)| compact(text) != compact(&sample) && compact(text) != want),
            "lyrics off still painted the sample"
        );
        let sample_paint = on_words
            .iter()
            .find(|(text, _)| compact(text) == want)
            .unwrap_or_else(|| panic!("lyrics on did not paint the modelo's sample: {on_words:?}"));
        assert!(
            sample_paint.1 >= 2,
            "the sample is {} line(s), not two",
            sample_paint.1
        );
    }

    #[test]
    fn cores_shows_the_schemes_and_three_lights_and_outra_opens_the_picker() {
        let page = plugins_editor_tab(3);
        let shown = controls_of(&page);
        for index in 0..16 {
            assert!(
                shown.contains(&Control::BackdropScheme(index)),
                "scheme {index} missing"
            );
        }
        assert_eq!(
            click(&page, center(Control::BackdropScheme(0))),
            [Intent::BackdropScheme(0)]
        );
        use crate::backdrop::Slot;
        for (index, slot) in [Slot::Field, Slot::Light, Slot::Light2, Slot::Light3]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                click(&page, center(Control::BackdropColour(index))),
                [Intent::BackdropOther(slot)]
            );
        }
    }

    #[test]
    fn the_picker_drag_asks_to_change_the_draft_colour() {
        let mut page = plugins_editor_tab(3);
        let Page::Plugins(inner) = &mut page else {
            unreachable!("plugins");
        };
        inner.picker = Some(super::super::FundoPicker {
            slot: crate::backdrop::Slot::Light,
            colour: [0xd4, 0x8c, 0x64],
            hex: "#d48c64".to_owned(),
        });
        let ctx = fresh();
        let _ = render(&ctx, &page, Vec::new());
        let first = render(&ctx, &page, Vec::new());
        let card = first
            .controls
            .iter()
            .find(|(control, _)| *control == Control::BackdropPicker)
            .expect("picker")
            .1;
        let metrics = Metrics::new(1.0);
        let shade = Rect::from_min_size(
            card.min + Vec2::new(metrics.px(12.0), metrics.px(12.0 + 18.0)),
            Vec2::new(
                metrics.px(patmos_kit::COLOUR_PICKER_W - 24.0),
                metrics.px(patmos_kit::SHADE),
            ),
        );
        let aim = Pos2::new(shade.right() - 2.0, shade.top() + 2.0);
        let events = vec![
            egui::Event::PointerMoved(aim),
            button(aim, true),
            button(aim, false),
        ];
        let intents = render(&ctx, &page, events).intents;
        assert!(
            intents
                .iter()
                .any(|intent| matches!(intent, Intent::BackdropPickerColor(_))),
            "a click on the shade sets a colour, got {intents:?}"
        );
        assert!(
            !shown_prompt(&page),
            "the editor picker is not the hex prompt"
        );
    }

    fn shown_prompt(page: &Page) -> bool {
        let Page::Plugins(inner) = page else {
            return false;
        };
        inner.other.is_some()
    }

    #[test]
    fn the_fundo_page_draws_every_control_inside_the_middle_column() {
        use super::super::shell::{Slot, body_of};
        for language in ["pt-BR", "en"] {
            for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                // The page is narrower than a wide sheet: the middle column of the shell.
                let (sheet, metrics) = body_of(size, Slot::SheetWide);
                let rect = Rect::from_center_size(
                    sheet.center(),
                    Vec2::new(sheet.width() * 0.6, sheet.height()),
                );
                let tr = Tr::new(language);
                for tab in 0..5 {
                    let Page::Plugins(mut page) = plugins_editor_tab(tab) else {
                        unreachable!("plugins");
                    };
                    page.in_sheet = false;
                    let ctx = fresh();
                    let mut drawn = Vec::new();
                    for _ in 0..2 {
                        drawn.clear();
                        let mut output = ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                ..Default::default()
                            },
                            |ui| {
                                let mut out = Out {
                                    intents: Vec::new(),
                                    controls: Vec::new(),
                                };
                                super::super::fundo::library_page(
                                    ui, rect, metrics, &tr, &page, &mut out,
                                );
                                drawn = out.controls;
                            },
                        );
                        output.textures_delta.clear();
                    }
                    assert!(!drawn.is_empty());
                    for (control, at) in drawn {
                        assert!(
                            rect.expand(1.0).contains_rect(at),
                            "{language} {size:?} tab {tab}: {control:?} at {at:?} leaves {rect:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_fundo_editor_fits_the_sheet_at_1280_by_680_and_at_the_smallest_scale() {
        use super::super::shell::{Slot, body_of};
        for language in ["pt-BR", "en"] {
            for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                let (rect, metrics) = body_of(size, Slot::SheetWide);
                let tr = Tr::new(language);
                for tab in 0..5 {
                    let Page::Plugins(mut page) = plugins_editor_tab(tab) else {
                        unreachable!("plugins");
                    };
                    page.in_sheet = true;
                    let ctx = fresh();
                    let mut over = f32::MIN;
                    for _ in 0..2 {
                        patmos_kit::scroll_probe_reset(&ctx);
                        ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                ..Default::default()
                            },
                            |ui| {
                                let mut out = Out {
                                    intents: Vec::new(),
                                    controls: Vec::new(),
                                };
                                super::super::fundo::body(ui, rect, metrics, &tr, &page, &mut out);
                            },
                        )
                        .drop_without_applying_deltas();
                        over = patmos_kit::scroll_overflow(&ctx);
                    }
                    assert!(
                        over <= 0.5,
                        "{language} tab {tab} {size:?}: sheet overflows by {over}"
                    );
                }
                let Page::Plugins(mut page) = plugins_editor_modelos() else {
                    unreachable!("plugins");
                };
                page.in_sheet = true;
                let ctx = fresh();
                let mut over = f32::MIN;
                for _ in 0..2 {
                    patmos_kit::scroll_probe_reset(&ctx);
                    ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            ..Default::default()
                        },
                        |ui| {
                            let mut out = Out {
                                intents: Vec::new(),
                                controls: Vec::new(),
                            };
                            super::super::fundo::body(ui, rect, metrics, &tr, &page, &mut out);
                        },
                    )
                    .drop_without_applying_deltas();
                    over = patmos_kit::scroll_overflow(&ctx);
                }
                assert!(
                    over <= 0.5,
                    "{language} modelos {size:?}: sheet overflows by {over}"
                );
                let Page::Plugins(mut page) = plugins_editor() else {
                    unreachable!("plugins");
                };
                page.in_sheet = true;
                page.export_card = Some(super::super::FundoExportCard {
                    size: 0,
                    fps: 0,
                    format: 0,
                    projector: false,
                });
                let ctx = fresh();
                let mut over = f32::MIN;
                for _ in 0..2 {
                    patmos_kit::scroll_probe_reset(&ctx);
                    ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            ..Default::default()
                        },
                        |ui| {
                            let mut out = Out {
                                intents: Vec::new(),
                                controls: Vec::new(),
                            };
                            super::super::fundo::body(ui, rect, metrics, &tr, &page, &mut out);
                        },
                    )
                    .drop_without_applying_deltas();
                    over = patmos_kit::scroll_overflow(&ctx);
                }
                assert!(
                    over <= 0.5,
                    "{language} export card {size:?}: sheet overflows by {over}"
                );
            }
        }
    }

    #[test]
    fn the_tile_menu_acts_on_its_own_look() {
        let mut page = plugins(true);
        if let Page::Plugins(inner) = &mut page {
            inner.menu = Some(3);
        }
        assert_eq!(
            click(&page, center(Control::BackdropMenuFavorite)),
            [Intent::BackdropFavorite(3)]
        );
        assert_eq!(
            click(&page, center(Control::BackdropMenuExport)),
            [Intent::BackdropExport(Some(3))]
        );
        assert_eq!(
            click(&page, center(Control::BackdropMenuEdit)),
            [Intent::BackdropEdit(Some(3))]
        );
        assert_eq!(
            click(&page, center(Control::BackdropMenuDelete)),
            [Intent::BackdropDelete(3)]
        );
        // The live look's "Apagar" is there and does nothing.
        if let Page::Plugins(inner) = &mut page {
            inner.menu = Some(1);
        }
        assert_eq!(click(&page, center(Control::BackdropMenuDelete)), []);
    }

    #[test]
    fn the_updates_buttons_fit_inside_the_page() {
        let ctx = fresh();
        let states = [
            available(true),
            available(false),
            UpdateState::Confirming {
                version: "0.4.1".to_owned(),
            },
            UpdateState::Ready,
        ];
        for state in states {
            let page = updates(state);
            let _ = render(&ctx, &page, Vec::new());
            for (control, rect) in render(&ctx, &page, Vec::new()).controls {
                assert!(
                    rect.left() >= 10.0 && rect.right() <= 10.0 + WIDTH,
                    "{control:?} {rect:?}"
                );
            }
        }
    }

    #[test]
    fn long_release_notes_are_cut_with_an_ellipsis() {
        let long = "a".repeat(NOTES_CHARS + 50);
        let cut = shorten(&long, NOTES_CHARS);
        assert_eq!(cut.chars().count(), NOTES_CHARS + 1);
        assert!(cut.ends_with('…'));
        assert_eq!(shorten("curto", NOTES_CHARS), "curto");
    }

    #[test]
    fn statuses_are_sentences_without_codes_or_tokens() {
        let tr = tr();
        assert_eq!(phone_status(&tr, false, 3), "Desligado");
        let on = phone_status(&tr, true, 2);
        assert!(on.contains('2') && on.starts_with("Ligado"), "{on}");
        assert_eq!(
            tone_color(&patmos_kit::Theme::patmos(), Tone::Warning),
            patmos_kit::Theme::patmos().black_text,
            "a warning uses the warning colour"
        );
    }

    fn emet_page() -> Page {
        Page::Emet(EmetIn {
            connection: super::super::emet::Connection::Yes {
                church: "Igreja Central".to_owned(),
                host: "emet.example.org".to_owned(),
            },
            status: super::super::emet::Line::Quiet("Última vez: hoje às 14:02.".to_owned()),
        })
    }

    fn emet_connect(key: &str, busy: bool) -> Page {
        Page::Emet(EmetIn {
            connection: super::super::emet::Connection::Not {
                address: "https://emet.example.org".to_owned(),
                key: key.to_owned(),
                busy,
            },
            status: super::super::emet::Line::None,
        })
    }

    fn emet_inner(page: &mut Page) -> &mut EmetIn {
        let Page::Emet(inner) = page else {
            unreachable!("emet");
        };
        inner
    }

    #[test]
    fn the_emet_page_connects_with_an_address_and_a_key() {
        let empty = emet_connect("", false);
        let shown = controls_of(&empty);
        for control in [Control::EmetBase, Control::EmetKey, Control::EmetConnect] {
            assert!(shown.contains(&control), "{control:?}");
        }
        assert!(
            click(&empty, center(Control::EmetConnect)).is_empty(),
            "no key, no connect"
        );
        let ready = emet_connect("chave", false);
        assert_eq!(
            click(&ready, center(Control::EmetConnect)),
            [Intent::EmetConnect]
        );
        let busy = emet_connect("chave", true);
        assert!(click(&busy, center(Control::EmetConnect)).is_empty());
        assert_eq!(
            rect_of(&ready, Control::EmetConnect),
            rect_of(&busy, Control::EmetConnect),
            "Conectar does not move while it waits"
        );
    }

    #[test]
    fn the_connected_page_only_holds_the_connection() {
        let page = emet_page();
        assert_eq!(controls_of(&page), [Control::EmetDisconnect]);
        assert_eq!(
            click(&page, center(Control::EmetDisconnect)),
            [Intent::EmetDisconnect]
        );
        let mut working = emet_page();
        emet_inner(&mut working).status =
            super::super::emet::Line::Working("Baixando a mídia… 2 de 3".to_owned(), 0.6);
        assert!(click(&working, center(Control::EmetDisconnect)).is_empty());
        assert_eq!(
            rect_of(&page, Control::EmetDisconnect),
            rect_of(&working, Control::EmetDisconnect)
        );
    }

    /// The Emet page does not scroll: its last control ends inside the body at both sizes.
    #[test]
    fn the_emet_page_fits_at_1280_by_680_and_at_the_smallest_scale() {
        for language in ["pt-BR", "en"] {
            for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                for (page, last) in [
                    (emet_page(), Control::EmetDisconnect),
                    (emet_connect("chave", false), Control::EmetConnect),
                ] {
                    let (rect, metrics) = page_area(size);
                    let tr = Tr::new(language);
                    let nav = Nav::quiet(Row::Emet);
                    let ctx = fresh();
                    let mut bottom = f32::MAX;
                    for _ in 0..2 {
                        ctx.run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                                ..Default::default()
                            },
                            |ui| {
                                let out = body(ui, rect, metrics, &tr, &page, &nav);
                                bottom = out
                                    .controls
                                    .iter()
                                    .find(|(found, _)| *found == last)
                                    .expect("drawn")
                                    .1
                                    .bottom();
                            },
                        )
                        .drop_without_applying_deltas();
                    }
                    assert!(
                        bottom <= rect.bottom() + 0.5,
                        "{last:?} {language} {size:?}: {bottom} > {}",
                        rect.bottom()
                    );
                }
            }
        }
    }

    /// One frame of `page` in the real topic body of a window of `size`, in `language`; returns how
    /// far the scroll area overflows (zero or less: nothing scrolls).
    /// The page body the centre column gives Configurações, list included.
    fn page_area(size: Vec2) -> (Rect, Metrics) {
        use super::super::shell::{Busy, Centre, OpenItem, Visibility};
        let window = Rect::from_min_size(Pos2::ZERO, size);
        let metrics = super::super::window_metrics(size, super::super::SizeChoice::Auto);
        let laid = super::super::shell::regions(
            window,
            Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                fundos_rows: 1,
                preview: false,
            },
            metrics,
            Centre {
                open: OpenItem::Song,
                busy: Busy::None,
                page: true,
                fundos_expanded: false,
            },
        );
        let parts = super::super::page::parts(laid.editor, metrics, false);
        (parts.body, metrics)
    }

    fn overflow_in(language: &str, size: Vec2, page: &Page) -> f32 {
        let (rect, metrics) = page_area(size);
        let tr = Tr::new(language);
        let nav = Nav::quiet(row_of(topic_of(page)).unwrap_or(Row::Output));
        let ctx = fresh();
        let mut last = f32::MIN;
        for _ in 0..2 {
            patmos_kit::scroll_probe_reset(&ctx);
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ui| {
                    let _ = body(ui, rect, metrics, &tr, page, &nav);
                },
            )
            .drop_without_applying_deltas();
            last = patmos_kit::scroll_overflow(&ctx);
        }
        last
    }

    #[test]
    fn fundo_keeps_a_grid_and_an_unclipped_filter_at_1280_by_680() {
        for language in ["pt-BR", "en"] {
            for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                let (rect, metrics) = page_area(size);
                let body = content_rect(rect, metrics);
                let tr = Tr::new(language);
                let nav = Nav::quiet(Row::Output);
                let page = plugins(true);
                let ctx = fresh();
                let mut controls = Vec::new();
                for _ in 0..2 {
                    ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            ..Default::default()
                        },
                        |ui| {
                            controls = super::body(ui, rect, metrics, &tr, &page, &nav).controls;
                        },
                    )
                    .drop_without_applying_deltas();
                }
                let rect_of = |control: Control| {
                    controls
                        .iter()
                        .find(|(found, _)| *found == control)
                        .unwrap_or_else(|| panic!("{language} {size:?}: {control:?}"))
                        .1
                };
                let first = rect_of(Control::BackdropTile(1));
                let second = rect_of(Control::BackdropTile(2));
                assert!(
                    first.width() > 0.0 && first.height() > 0.0,
                    "{language} {size:?}: grid tile {first:?}"
                );
                assert!(
                    (first.top() - second.top()).abs() < 0.5 && second.left() > first.right(),
                    "{language} {size:?}: the grid lost its second column"
                );
                let filter = rect_of(Control::BackdropFilter);
                let new = rect_of(Control::BackdropNew);
                for (name, drawn) in [("filter", filter), ("new", new)] {
                    assert!(
                        drawn.left() + 0.5 >= body.left()
                            && drawn.right() <= body.right() + 0.5
                            && drawn.top() + 0.5 >= body.top()
                            && drawn.bottom() <= body.bottom() + 0.5,
                        "{language} {size:?}: {name} {drawn:?} leaves the body {body:?}"
                    );
                }
                assert!(
                    filter.right() <= new.left() + 0.5
                        || new.right() <= filter.left() + 0.5
                        || filter.bottom() <= new.top() + 0.5
                        || new.bottom() <= filter.top() + 0.5,
                    "{language} {size:?}: filter {filter:?} overlaps Novo fundo {new:?}"
                );
            }
        }
    }

    #[test]
    fn no_settings_page_scrolls_at_1280_by_680_or_at_the_smallest_scale_in_both_languages() {
        let pages = [
            (
                "language",
                Page::Language(LanguageIn {
                    selected: 1,
                    restart: true,
                }),
            ),
            ("phone", phone(true)),
            ("phone off", phone(false)),
            ("obs", obs(true, true)),
            ("sound", sound()),
            (
                "output",
                Page::Output(OutputIn {
                    windowed: false,
                    monitor: 1,
                    lyric_fade_ms: 100,
                    lyric_smooth: true,
                    screens: vec![
                        screen("Dell UltraSharp U2720Q", 3840, 2160),
                        screen("HDMI-1", 1920, 1080),
                    ],
                    test_on: false,
                    output_open: true,
                    program_only: false,
                    resume_live: false,
                }),
            ),
            (
                "output windowed",
                Page::Output(OutputIn {
                    windowed: true,
                    monitor: 0,
                    lyric_fade_ms: 2000,
                    lyric_smooth: false,
                    screens: vec![
                        screen("Dell UltraSharp U2720Q", 3840, 2160),
                        screen("HDMI-1", 1920, 1080),
                    ],
                    test_on: false,
                    output_open: true,
                    program_only: false,
                    resume_live: false,
                }),
            ),
            ("updates", updates(available(true))),
            ("plugins", plugins(true)),
            ("plugins off", plugins(false)),
            ("plugins export", plugins_export()),
            ("plugins editor", plugins_editor()),
            ("plugins editor cores", plugins_editor_tab(3)),
            ("plugins editor camadas", plugins_editor_tab(4)),
            ("plugins editor modelos", plugins_editor_modelos()),
            ("emet", emet_page()),
        ];
        let mut failures = Vec::new();
        for language in ["pt-BR", "en"] {
            for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                for (name, page) in &pages {
                    let over = overflow_in(language, size, page);
                    if over > 0.5 {
                        failures.push(format!("{name} {language} {size:?} overflows by {over}"));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn the_seven_obs_states_fit_in_both_languages_at_both_sizes() {
        let states = [
            ("obs-status-off", Tone::Neutral),
            ("obs-status-connecting", Tone::Neutral),
            ("obs-status-connected", Tone::Good),
            ("obs-status-wrong-password", Tone::Warning),
            ("obs-status-not-found", Tone::Warning),
            ("obs-status-timeout", Tone::Warning),
            ("obs-status-other", Tone::Warning),
        ];
        let mut failures = Vec::new();
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for (id, tone) in states {
                let mut page = obs(true, true);
                let Page::Obs(inner) = &mut page else {
                    unreachable!()
                };
                inner.status = tr.t_args(
                    id,
                    &[
                        ("version", "31.0.2".to_owned()),
                        ("error", "connection reset by peer".to_owned()),
                    ],
                );
                inner.tone = tone;
                inner.missing_input = None;
                inner.links.other = false;
                for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                    let over = overflow_in(language, size, &page);
                    if over > 0.5 {
                        failures.push(format!("{id} {language} {size:?} overflows by {over}"));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    fn nav_with(chosen: Row, word: Option<&str>, status: Status) -> Nav {
        let mut nav = Nav::quiet(chosen);
        for row in Row::ALL {
            nav.marks[row.index()] = RowMark {
                word: word.map(str::to_owned),
                status,
            };
        }
        nav
    }

    fn row_rects(nav: &Nav) -> Vec<Rect> {
        let ctx = fresh();
        let page = phone(true);
        render_nav(&ctx, &page, nav, Vec::new())
            .controls
            .into_iter()
            .filter_map(|(control, rect)| match control {
                Control::Nav(index) => Some((index, rect)),
                _ => None,
            })
            .collect::<std::collections::BTreeMap<_, _>>()
            .into_values()
            .collect()
    }

    #[test]
    fn each_row_opens_its_topic_and_the_chosen_row_follows_the_topic() {
        use super::super::floating::Topic;
        let page = phone(true);
        let ctx = fresh();
        let shown = render_nav(&ctx, &page, &quiet(), Vec::new());
        assert_eq!(
            shown
                .controls
                .iter()
                .filter(|(control, _)| matches!(control, Control::Nav(_)))
                .count(),
            Row::ALL.len()
        );
        for row in Row::ALL {
            let opened = click_nav(&page, &Nav::quiet(row), row);
            assert_eq!(opened, vec![Intent::Open(row.topic())], "{row:?}");
            assert_eq!(row_of(row.topic()), Some(row));
        }
        assert_eq!(row_of(Topic::Settings), Some(Row::Output));
        assert_eq!(row_of(Topic::Songs), None);
    }

    fn click_nav(page: &Page, nav: &Nav, row: Row) -> Vec<Intent> {
        let ctx = fresh();
        let _ = render_nav(&ctx, page, nav, Vec::new());
        let first = render_nav(&ctx, page, nav, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(control, _)| *control == Control::Nav(row.index()))
            .unwrap_or_else(|| panic!("{row:?} was not drawn"))
            .1
            .center();
        let events = vec![
            egui::Event::PointerMoved(pos),
            button(pos, true),
            button(pos, false),
        ];
        render_nav(&ctx, page, nav, events).intents
    }

    #[test]
    fn row_rects_do_not_move_with_the_choice_or_the_status() {
        let first = row_rects(&nav_with(Row::Output, None, Status::Off));
        assert_eq!(first.len(), Row::ALL.len());
        let metrics = Metrics::new(1.0);
        for rect in &first {
            assert_eq!(rect.width(), SIDEBAR_W);
            assert_eq!(rect.height(), metrics.px(size::CONTROL));
        }
        for chosen in Row::ALL {
            for (word, status) in [
                (None, Status::Off),
                (Some("nova versão"), Status::Look),
                (Some("sem conexão"), Status::Broken),
                (Some("sem projetor"), Status::Broken),
            ] {
                assert_eq!(
                    row_rects(&nav_with(chosen, word, status)),
                    first,
                    "{chosen:?} {word:?} {status:?}"
                );
            }
        }
    }

    #[test]
    fn the_root_dot_is_the_worst_row_and_only_amber_or_red() {
        let theme = patmos_kit::Theme::patmos();
        assert_eq!(Nav::quiet(Row::Output).alert(), Alert::None);
        assert!(alert_color(&theme, Alert::None).is_none());
        let mut green = Nav::quiet(Row::Phone);
        green.marks[Row::Phone.index()] = RowMark {
            word: None,
            status: Status::Off,
        };
        assert_eq!(
            green.alert(),
            Alert::None,
            "a quiet row does not light the root"
        );
        let mut amber = green.clone();
        amber.marks[Row::Updates.index()].status = Status::Look;
        assert_eq!(amber.alert(), Alert::Look);
        assert_eq!(alert_color(&theme, Alert::Look), Some(theme.emphasis));
        let mut both = amber.clone();
        both.marks[Row::Obs.index()].status = Status::Broken;
        assert_eq!(both.alert(), Alert::Broken, "red is worse than amber");
        assert_eq!(
            alert_color(&theme, Alert::Broken),
            Some(theme.tones.danger.fill)
        );
    }

    #[test]
    fn every_row_word_fits_beside_its_name_in_both_languages() {
        let ctx = fresh();
        let _ = render(&ctx, &sound(), Vec::new());
        let metrics = Metrics::new(1.0);
        let width = |text: &str, role: TextRole| {
            ctx.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(text.to_owned(), metrics.font(role), Color32::PLACEHOLDER)
                    .size()
                    .x
            })
        };
        // The row, less the pill's insets and the text's, and less the word and its gap.
        let name_room = SIDEBAR_W - space::SM * 4.5 - ROW_WORD_W;
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for (row, id) in [
                (Row::Output, "settings-row-no-projector"),
                (Row::Obs, "settings-row-obs-down"),
                (Row::Updates, "settings-row-updates-new"),
                (Row::Updates, "settings-row-updates-failed"),
            ] {
                let word = tr.t(id);
                let name = tr.t(row.label_id());
                assert!(width(&word, TextRole::Small) <= ROW_WORD_W, "{word}");
                assert!(width(&name, TextRole::Body) <= name_room, "{name}");
            }
        }
    }
}
