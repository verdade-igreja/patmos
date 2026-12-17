//! Pages of the "Configurações" menu: Celular, OBS, Som, Tela de saída, Diagnóstico,
//! Atualizações, Plugins and Emet.
//!
//! A page is drawn inside the topic panel's body. It takes plain, owned data ([`Page`]) and
//! returns [`Intent`]s. It never reads the application, so what it shows is only what the
//! caller chose to put in it. Statuses are sentences that never carry the pairing code or a
//! token (see [`phone_status`] and [`obs_status`]).

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{self, Color32, Rect, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics, TextRole};
use std::time::Instant;

const QR_SIZE: f32 = 176.0;
/// The Plugins page preview of the draft, in design pixels.
const PREVIEW_H: f32 = 96.0;

/// What one page shows. Only the page of the open topic is built.
pub(crate) enum Page {
    Phone(PhoneIn),
    Obs(ObsIn),
    Sound(SoundIn),
    Output(OutputIn),
    Diagnostics(DiagIn),
    Updates(UpdatesIn),
    Plugins(PluginsIn),
    Emet(EmetIn),
    /// Part 11's draft page, drawn by `settings_design` for the design screen.
    #[cfg(feature = "design")]
    Draft(super::settings_design::Draft),
}

/// Where a video export of the draft stands. The page turns this into a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExportNote {
    Idle,
    Running(u32),
    Done,
    Failed(&'static str),
}

/// The Plugins page: the live switch, the library, and the draft being designed.
///
/// The preview is the draft. Nothing here changes the projector until "Put live".
pub(crate) struct PluginsIn {
    pub on: bool,
    pub recipe: patmos_backdrop::Recipe,
    pub started: Instant,
    pub at: Instant,
    pub scene: String,
    pub brightness: f32,
    pub loop_fraction: f32,
    pub loop_seconds: f32,
    pub background: String,
    pub accent: String,
    pub name: String,
    pub families: Vec<String>,
    pub family: usize,
    pub favorites_only: bool,
    /// One page of names, padded so the list is always the same height.
    pub recipes: Vec<String>,
    /// How many of `recipes` are real. The rest are the empty label.
    pub filled: usize,
    pub chosen: Option<usize>,
    pub page_prev: bool,
    pub page_next: bool,
    pub can_favorite: bool,
    pub favorite_on: bool,
    pub live_name: String,
    pub export: ExportNote,
}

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
    pub urls: Vec<String>,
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

pub(crate) struct SoundIn {
    pub devices: Vec<DeviceChoice>,
    pub selected: Option<usize>,
    pub loading: bool,
    /// 0 to 1.
    pub volume: f32,
    pub percent: u8,
    pub muted: bool,
}

pub(crate) struct OutputIn {
    /// `--windowed`: the output window is moved by hand, so there is no monitor to choose.
    /// The lyric fade stays editable.
    pub windowed: bool,
    pub monitor: usize,
    /// Milliseconds of one lyric-fade leg.
    pub lyric_fade_ms: u32,
    /// One label per screen, already `name · width×height`.
    pub screens: Vec<String>,
}

pub(crate) struct DiagIn {
    pub key_to_paint: String,
    pub frames: String,
    pub output_size: String,
    pub stress: bool,
    pub log_path: Option<String>,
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

pub(crate) struct UpdatesIn {
    pub current: String,
    pub state: UpdateState,
    /// "Procurar atualizações ao abrir".
    pub check_on_open: bool,
}

/// Configurações → Emet. Status is already a sentence, and it never contains the token.
pub(crate) struct EmetIn {
    pub base_url: String,
    pub token: String,
    pub church_id: String,
    /// "Name · when", in the order Emet sent.
    pub services: Vec<String>,
    pub chosen: Option<usize>,
    pub busy: bool,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    UpdatesCheck,
    UpdatesInstall,
    UpdatesConfirm,
    UpdatesCancel,
    UpdatesInstallNow,
    UpdatesOpenPage,
    UpdatesCheckOnOpen(bool),
    PhoneSwitch(bool),
    PhoneNewCode,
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
    Copy(String),
    SoundDevice(Option<String>),
    SoundVolume(f32),
    SoundMute(bool),
    OutputMonitor(usize),
    /// The typed lyric-fade leg. Applied when it is a whole number of milliseconds from 0 to 2000.
    LyricFade(String),
    Stress(bool),
    BackdropSwitch(bool),
    BackdropFavorites(bool),
    BackdropFamily(usize),
    BackdropPick(usize),
    BackdropPage(i32),
    BackdropScene(i32),
    BackdropBrightness(f32),
    BackdropLoop(f32),
    BackdropBackground(String),
    BackdropBackgroundCommit,
    BackdropAccent(String),
    BackdropAccentCommit,
    BackdropName(String),
    BackdropSave,
    BackdropUse,
    BackdropFavorite,
    BackdropExport,
    EmetBase(String),
    EmetToken(String),
    EmetChurch(String),
    EmetCommit,
    EmetPick(usize),
    EmetDownload,
    EmetApply,
    EmetMedia,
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
    PhoneSwitch,
    PhoneNewCode,
    PhoneAddress,
    PhoneRevoke(usize),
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
    ObsCopy(usize),
    SoundDevice,
    SoundVolume,
    SoundMute,
    OutputMonitor,
    LyricFade,
    Stress,
    BackdropSwitch,
    BackdropFavorites,
    BackdropFamily,
    BackdropRecipe,
    BackdropEarlier,
    BackdropLater,
    BackdropFavorite,
    BackdropScenePrev,
    BackdropSceneNext,
    BackdropBrightness,
    BackdropLoop,
    BackdropBackground,
    BackdropAccent,
    BackdropName,
    BackdropSave,
    BackdropUse,
    BackdropExport,
    EmetBase,
    EmetToken,
    EmetChurch,
    EmetDownload,
    EmetApply,
    EmetMedia,
    EmetService,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// "Remoto desligado", or "Remoto ligado · 2 celulares" with the phones seen in the last 6 s.
pub(crate) fn phone_status(tr: &Tr, on: bool, seen: usize) -> String {
    if !on {
        return tr.t("settings-phone-off");
    }
    tr.t_args("settings-phone-on", &[("n", seen.to_string())])
}

/// What the Configurações menu marks: the phone remote (with the phones seen), OBS and a new
/// version.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    /// `Some(phones seen in the last 6 s)` while the remote is on.
    pub phone: Option<usize>,
    /// OBS is switched on and not connected.
    pub obs_warning: bool,
    /// A newer version was found and is not installed yet.
    pub update: bool,
}

pub(crate) fn tone_color(theme: &patmos_kit::Theme, tone: Tone) -> Color32 {
    match tone {
        Tone::Neutral => theme.text.muted,
        Tone::Good => theme.accent.light,
        Tone::Warning => theme.black_text,
    }
}

/// Draws `page` in `rect`, which is the body of the topic panel. A tall page scrolls.
pub(super) fn body(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, tr: &Tr, page: &Page) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("settings-body")
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    #[cfg(feature = "design")]
    if let Page::Draft(draft) = page {
        super::settings_design::body(&mut child, rect, metrics, tr.lang() == "en", draft);
        return out;
    }
    // The service list is the only part of Emet that scrolls. The connection stays put,
    // and it is not wrapped in the page scroll the fit test measures for the other pages.
    let draw = |ui: &mut egui::Ui, out: &mut Out| {
        ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(patmos_kit::space::SM));
        let mut page_ui = Form {
            ui,
            metrics,
            tr,
            out,
        };
        match page {
            Page::Phone(page) => page_ui.phone(page),
            Page::Obs(page) => page_ui.obs(page),
            Page::Sound(page) => page_ui.sound(page),
            Page::Output(page) => page_ui.output(page),
            Page::Diagnostics(page) => page_ui.diagnostics(page),
            Page::Updates(page) => page_ui.updates(page),
            Page::Plugins(page) => page_ui.plugins(page),
            Page::Emet(page) => page_ui.emet(page),
            #[cfg(feature = "design")]
            Page::Draft(_) => {}
        }
    };
    if matches!(page, Page::Emet(_)) {
        draw(&mut child, &mut out);
    } else {
        patmos_kit::scroll_y(&mut child, "settings-scroll", |ui| draw(ui, &mut out));
    }
    out
}

struct Form<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    out: &'a mut Out,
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
                ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(patmos_kit::space::SM));
            }
            left(&mut Form {
                ui: a,
                metrics,
                tr,
                out: &mut *out,
            });
            right(&mut Form {
                ui: b,
                metrics,
                tr,
                out: &mut *out,
            });
        });
    }

    /// Design-pixel width of the room this form has, so a control fills its window.
    fn form_w(&self) -> f32 {
        (self.ui.available_width() / self.metrics.scale.max(f32::MIN_POSITIVE))
            .floor()
            .max(1.0)
    }

    fn heading(&mut self, text: &str) {
        self.ui.add_space(self.metrics.px(patmos_kit::space::SM));
        patmos_kit::section_header(self.ui, self.metrics, ("settings-heading", text), text);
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
                width: self.form_w(),
            },
        );
        self.record(control, response.rect);
        response
            .intent
            .map(|patmos_kit::ChoiceIntent::Choose(index)| index)
    }

    fn phone(&mut self, page: &PhoneIn) {
        let label = self.tr.t("remote");
        if self.switch(Control::PhoneSwitch, &label, page.on) {
            self.out.intents.push(Intent::PhoneSwitch(!page.on));
        }
        self.note(&page.status, tone_color(&self.ui.theme(), Tone::Neutral));
        if page.on {
            if let Some(url) = &page.pairing_url {
                self.selectable(url);
                if let Some(texture) = &page.qr {
                    let side = self.metrics.px(QR_SIZE);
                    self.ui.add(
                        egui::Image::from_texture(texture).fit_to_exact_size(Vec2::splat(side)),
                    );
                }
                let label = self.tr.t("remote-new-code");
                self.press(Control::PhoneNewCode, &label, Intent::PhoneNewCode);
            }
            let heading = self.tr.t("remote-addresses");
            self.heading(&heading);
            if let Some(message) = &page.no_address {
                self.note(message, self.ui.theme().text.muted);
            } else {
                let labels: Vec<&str> = page.addresses.iter().map(String::as_str).collect();
                if let Some(index) = self.pick(Control::PhoneAddress, &labels, page.chosen, 1) {
                    self.out.intents.push(Intent::PhoneAddress(index));
                }
            }
        }
        let heading = self.tr.t("remote-paired");
        self.heading(&heading);
        if page.paired.is_empty() {
            let none = self.tr.t("remote-none");
            self.note(&none, self.ui.theme().text.muted);
        }
        let revoke = self.tr.t("remote-revoke");
        for (index, phone) in page.paired.iter().enumerate() {
            self.ui.label(
                egui::RichText::new(&phone.name)
                    .font(self.metrics.font(TextRole::Body))
                    .color(self.ui.theme().text.primary),
            );
            self.note(&phone.seen, self.ui.theme().text.muted);
            self.press_with(
                Control::PhoneRevoke(index),
                &revoke,
                Intent::PhoneRevoke(phone.id),
                patmos_kit::Button::new(&revoke).purpose(Purpose::Delete),
                patmos_kit::BUTTON_W,
            );
        }
    }

    fn obs(&mut self, page: &ObsIn) {
        let commit = std::cell::Cell::new(false);
        self.two_columns(
            |form| form.obs_connection(page, &commit),
            |form| form.obs_playback(page, &commit),
        );
        if commit.get() {
            self.out.intents.push(Intent::ObsCommit);
        }
    }

    fn obs_connection(&mut self, page: &ObsIn, commit_all: &std::cell::Cell<bool>) {
        let connect = self.tr.t("obs-connect");
        if self.switch(Control::ObsSwitch, &connect, page.on) {
            self.out.intents.push(Intent::ObsSwitch(!page.on));
            self.out.intents.push(Intent::ObsCommit);
        }
        let mut commit = false;
        let caption = self.tr.t("obs-host");
        let (text, done) = self.field(
            Control::ObsHost,
            &caption,
            None,
            &page.host,
            "192.168.0.20",
            false,
            false,
        );
        commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::ObsHost(text));
        }
        let caption = self.tr.t("obs-port");
        let (text, done) = self.field(
            Control::ObsPort,
            &caption,
            None,
            &page.port,
            "",
            false,
            false,
        );
        commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::ObsPort(text));
        }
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
        commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::ObsPassword(text));
        }
        self.note(&page.status, tone_color(&self.ui.theme(), page.tone));
        if let Some(name) = &page.missing_input {
            let text = self
                .tr
                .t_args("obs-source-missing", &[("name", name.clone())]);
            self.note(&text, self.ui.theme().black_text);
        }
        let test = self.tr.t("obs-test");
        let response = patmos_kit::Button::new(&test)
            .width(patmos_kit::Width::Fixed(patmos_kit::BUTTON_W))
            .enabled(page.can_test)
            .show(self.ui, self.metrics, Control::ObsTest);
        self.record(Control::ObsTest, response.rect);
        if page.can_test && response.intent.is_some() {
            self.out.intents.push(Intent::ObsTest);
        }
        let hint = self.tr.t("obs-ws-hint");
        self.note(&hint, self.ui.theme().text.muted);
        commit_all.set(commit_all.get() | commit);
    }

    fn obs_playback(&mut self, page: &ObsIn, commit_all: &std::cell::Cell<bool>) {
        let mut commit = false;
        let heading = self.tr.t("settings-obs-playback");
        self.heading(&heading);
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
        commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::ObsMediaInput(text));
        }
        commit_all.set(commit_all.get() | commit);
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

        let heading = self.tr.t("settings-obs-links");
        self.heading(&heading);
        self.obs_links(&page.links);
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

    fn obs_links(&mut self, links: &ObsLinks) {
        if !links.remote_on {
            let text = self.tr.t("obs-off");
            self.note(&text, self.ui.theme().text.primary);
            let label = self.tr.t("obs-turn-on");
            self.press(Control::ObsRemoteOn, &label, Intent::ObsRemoteOn);
            return;
        }
        let label = self.tr.t(if links.has_link {
            "obs-new-link"
        } else {
            "obs-generate"
        });
        self.press(Control::ObsLink, &label, Intent::ObsLink);
        if links.keep_note {
            let note = self.tr.t("obs-keep");
            self.note(&note, self.ui.theme().text.muted);
        }
        if let Some(message) = &links.no_address {
            self.note(message, self.ui.theme().text.muted);
        }
        let copy = self.tr.t("obs-copy");
        let mut index = 0;
        for page in &links.pages {
            self.note(&page.label, self.ui.theme().text.muted);
            for url in &page.urls {
                self.selectable(url);
                self.press(Control::ObsCopy(index), &copy, Intent::Copy(url.clone()));
                index += 1;
            }
        }
        if !links.pages.is_empty() {
            let hint = self.tr.t("obs-hint");
            self.note(&hint, self.ui.theme().text.muted);
        }
    }

    fn sound(&mut self, page: &SoundIn) {
        let heading = self.tr.t("sound-device");
        self.heading(&heading);
        let labels: Vec<&str> = page
            .devices
            .iter()
            .map(|device| device.label.as_str())
            .collect();
        if let Some(index) = self.pick(Control::SoundDevice, &labels, page.selected, 1) {
            self.out
                .intents
                .push(Intent::SoundDevice(page.devices[index].name.clone()));
        }
        if page.loading {
            let text = self.tr.t("sound-devices-loading");
            self.note(&text, self.ui.theme().text.muted);
        }
        let heading = self
            .tr
            .t_args("settings-sound-volume", &[("n", page.percent.to_string())]);
        self.heading(&heading);
        let response = patmos_kit::slider(
            self.ui,
            self.metrics,
            Control::SoundVolume,
            patmos_kit::Slider {
                label: &heading,
                value: page.volume,
                enabled: true,
                width: self.form_w(),
            },
        );
        self.record(Control::SoundVolume, response.rect);
        if let Some(patmos_kit::SliderIntent::Set(fraction)) = response.intent {
            self.out.intents.push(Intent::SoundVolume(fraction));
        }
        let label = self.tr.t("sound-mute");
        if self.switch(Control::SoundMute, &label, page.muted) {
            self.out.intents.push(Intent::SoundMute(!page.muted));
        }
    }

    fn output(&mut self, page: &OutputIn) {
        let caption = self.tr.t("settings-lyric-fade");
        let help = self.tr.t("settings-lyric-fade-help");
        let value = page.lyric_fade_ms.to_string();
        let (text, _) = self.field(
            Control::LyricFade,
            &caption,
            Some(&help),
            &value,
            "100",
            false,
            true,
        );
        if let Some(text) = text {
            self.out.intents.push(Intent::LyricFade(text));
        }
        let heading = self.tr.t("monitor");
        self.heading(&heading);
        if page.windowed {
            let text = self.tr.t("settings-output-windowed");
            self.note(&text, self.ui.theme().text.muted);
            return;
        }
        let labels: Vec<&str> = page.screens.iter().map(String::as_str).collect();
        let selected = (page.monitor < page.screens.len()).then_some(page.monitor);
        if let Some(index) = self.pick(Control::OutputMonitor, &labels, selected, 1) {
            self.out.intents.push(Intent::OutputMonitor(index));
        }
        let text = self.tr.t("settings-output-hint");
        self.note(&text, self.ui.theme().text.muted);
    }

    fn plugins(&mut self, page: &PluginsIn) {
        let label = self.tr.t("plugins-switch");
        if self.switch(Control::BackdropSwitch, &label, page.on) {
            self.out.intents.push(Intent::BackdropSwitch(!page.on));
        }
        let help = self.tr.t("plugins-help");
        self.note(&help, self.ui.theme().text.muted);
        self.two_columns(
            |form| form.plugin_library(page),
            |form| form.plugin_design(page),
        );
    }

    fn plugin_library(&mut self, page: &PluginsIn) {
        let heading = self.tr.t("plugins-library");
        self.heading(&heading);
        let label = self.tr.t("plugins-favorites");
        if self.switch(Control::BackdropFavorites, &label, page.favorites_only) {
            self.out
                .intents
                .push(Intent::BackdropFavorites(!page.favorites_only));
        }
        let labels: Vec<&str> = page.families.iter().map(String::as_str).collect();
        let selected = (page.family < labels.len()).then_some(page.family);
        if let Some(index) = self.pick(Control::BackdropFamily, &labels, selected, 3) {
            self.out.intents.push(Intent::BackdropFamily(index));
        }
        let labels: Vec<&str> = page.recipes.iter().map(String::as_str).collect();
        if let Some(index) = self.pick(Control::BackdropRecipe, &labels, page.chosen, 1)
            && index < page.filled
        {
            self.out.intents.push(Intent::BackdropPick(index));
        }
        let earlier = self.tr.t("plugins-earlier");
        let later = self.tr.t("plugins-later");
        self.button_row(vec![
            (
                Control::BackdropEarlier,
                earlier,
                Intent::BackdropPage(-1),
                Purpose::Plain,
                page.page_prev,
            ),
            (
                Control::BackdropLater,
                later,
                Intent::BackdropPage(1),
                Purpose::Plain,
                page.page_next,
            ),
        ]);
        let favorite = self.tr.t("plugins-favorite");
        self.press_with(
            Control::BackdropFavorite,
            &favorite,
            Intent::BackdropFavorite,
            patmos_kit::Button::new(&favorite)
                .purpose(Purpose::Plain)
                .enabled(page.can_favorite)
                .on(page.favorite_on),
            self.form_w(),
        );
        let live = if page.on {
            self.tr
                .t_args("plugins-live", &[("name", page.live_name.clone())])
        } else {
            self.tr.t("plugins-live-off")
        };
        self.note(&live, self.ui.theme().text.muted);
    }

    fn plugin_design(&mut self, page: &PluginsIn) {
        let width = self.ui.available_width();
        let height = self.metrics.px(PREVIEW_H);
        let (rect, _) = self
            .ui
            .allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        crate::backdrop::paint_preview(
            self.ui.painter(),
            rect,
            &page.recipe,
            page.started,
            page.at,
        );
        let note = self.tr.t("plugins-preview");
        self.note(&note, self.ui.theme().text.muted);
        self.note(&page.scene, self.ui.theme().text.primary);
        let previous = self.tr.t("plugins-scene-prev");
        let next = self.tr.t("plugins-scene-next");
        self.button_row(vec![
            (
                Control::BackdropScenePrev,
                previous,
                Intent::BackdropScene(-1),
                Purpose::Plain,
                true,
            ),
            (
                Control::BackdropSceneNext,
                next,
                Intent::BackdropScene(1),
                Purpose::Plain,
                true,
            ),
        ]);
        let bright = (page.brightness * 100.0).round() as u32;
        let label = self
            .tr
            .t_args("plugins-brightness", &[("n", bright.to_string())]);
        if let Some(fraction) =
            self.slider_line(Control::BackdropBrightness, &label, page.brightness)
        {
            self.out.intents.push(Intent::BackdropBrightness(fraction));
        }
        let seconds = page.loop_seconds.round().clamp(1.0, 999.0) as u32;
        let label = self
            .tr
            .t_args("plugins-loop", &[("n", seconds.to_string())]);
        if let Some(fraction) = self.slider_line(Control::BackdropLoop, &label, page.loop_fraction)
        {
            self.out.intents.push(Intent::BackdropLoop(fraction));
        }
        let caption = self.tr.t("plugins-background");
        let (text, commit) = self.line(
            Control::BackdropBackground,
            &caption,
            &page.background,
            "#001b37",
        );
        if let Some(text) = text {
            self.out.intents.push(Intent::BackdropBackground(text));
        }
        if commit {
            self.out.intents.push(Intent::BackdropBackgroundCommit);
        }
        let caption = self.tr.t("plugins-accent");
        let (text, commit) = self.line(Control::BackdropAccent, &caption, &page.accent, "#1d5f8a");
        if let Some(text) = text {
            self.out.intents.push(Intent::BackdropAccent(text));
        }
        if commit {
            self.out.intents.push(Intent::BackdropAccentCommit);
        }
        let caption = self.tr.t("plugins-name");
        let (text, _) = self.line(Control::BackdropName, &caption, &page.name, "");
        if let Some(text) = text {
            self.out.intents.push(Intent::BackdropName(text));
        }
        let save = self.tr.t("plugins-save");
        let use_live = self.tr.t("plugins-use");
        let export = self.tr.t("plugins-export");
        let export_on = !matches!(page.export, ExportNote::Running(_));
        self.button_row(vec![
            (
                Control::BackdropSave,
                save,
                Intent::BackdropSave,
                Purpose::Save,
                true,
            ),
            (
                Control::BackdropUse,
                use_live,
                Intent::BackdropUse,
                Purpose::Save,
                true,
            ),
            (
                Control::BackdropExport,
                export,
                Intent::BackdropExport,
                Purpose::Plain,
                export_on,
            ),
        ]);
        let status = match &page.export {
            ExportNote::Idle => self.tr.t("plugins-export-idle"),
            ExportNote::Running(percent) => self.tr.t_args(
                "plugins-export-running",
                &[("percent", percent.to_string())],
            ),
            ExportNote::Done => self.tr.t("plugins-export-done"),
            ExportNote::Failed(id) => self.tr.t(id),
        };
        self.note(&status, self.ui.theme().text.muted);
    }

    /// Equal buttons in one row. A disabled button keeps its rectangle and sends nothing.
    fn button_row(&mut self, buttons: Vec<(Control, String, Intent, Purpose, bool)>) {
        let count = buttons.len().max(1) as f32;
        let gap = patmos_kit::space::XS;
        let each = ((self.form_w() - gap * (count - 1.0)) / count)
            .floor()
            .max(1.0);
        let metrics = self.metrics;
        let tr = self.tr;
        let out = &mut *self.out;
        let spacing = self.ui.spacing().item_spacing.x;
        self.ui.spacing_mut().item_spacing.x = metrics.px(gap);
        self.ui.horizontal(|ui| {
            let mut form = Form {
                ui,
                metrics,
                tr,
                out,
            };
            for (control, label, intent, purpose, enabled) in buttons {
                form.press_with(
                    control,
                    &label,
                    intent,
                    patmos_kit::Button::new(&label)
                        .purpose(purpose)
                        .enabled(enabled),
                    each,
                );
            }
        });
        self.ui.spacing_mut().item_spacing.x = spacing;
    }

    fn slider_line(&mut self, control: Control, label: &str, value: f32) -> Option<f32> {
        self.note(label, self.ui.theme().text.muted);
        let response = patmos_kit::slider(
            self.ui,
            self.metrics,
            control,
            patmos_kit::Slider {
                label,
                value,
                enabled: true,
                width: self.form_w(),
            },
        );
        self.record(control, response.rect);
        response
            .intent
            .map(|patmos_kit::SliderIntent::Set(fraction)| fraction)
    }

    /// A captioned field without a help line, so the designer fits beside the library.
    fn line(
        &mut self,
        control: Control,
        caption: &str,
        value: &str,
        hint: &str,
    ) -> (Option<String>, bool) {
        let mut text = value.to_owned();
        let metrics = self.metrics;
        let width = self.form_w();
        let shown = patmos_kit::Field {
            label: caption,
            help: None,
            error: None,
            inline: false,
            no_help: true,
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
                        password: false,
                        number: false,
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

    fn updates(&mut self, page: &UpdatesIn) {
        let wide = self.form_w();
        let current = self.tr.t_args(
            "settings-updates-current",
            &[("version", page.current.clone())],
        );
        self.heading(&current);
        let busy = matches!(
            page.state,
            UpdateState::Checking | UpdateState::Downloading { .. }
        );
        if !busy {
            let label = self.tr.t("settings-updates-check");
            self.press_wide(Control::UpdatesCheck, &label, Intent::UpdatesCheck, wide);
        }
        match &page.state {
            UpdateState::Idle => {}
            UpdateState::Checking => {
                let text = self.tr.t("settings-updates-checking");
                self.note(&text, self.ui.theme().text.muted);
            }
            UpdateState::UpToDate => {
                let text = self.tr.t("settings-updates-latest");
                self.note(&text, self.ui.theme().accent.light);
            }
            UpdateState::Failed(problem) => {
                let text = self.tr.t(problem_id(*problem));
                self.note(&text, self.ui.theme().black_text);
            }
            UpdateState::Available {
                version,
                notes,
                installable,
            } => {
                let title = self
                    .tr
                    .t_args("settings-updates-new", &[("version", version.clone())]);
                self.heading(&title);
                if !notes.is_empty() {
                    let label = self.tr.t("settings-updates-notes");
                    self.note(&label, self.ui.theme().text.muted);
                    self.selectable(&shorten(notes, NOTES_CHARS));
                }
                if *installable {
                    let label = self.tr.t("settings-updates-install");
                    self.press_wide(
                        Control::UpdatesInstall,
                        &label,
                        Intent::UpdatesInstall,
                        wide,
                    );
                } else {
                    let hint = self.tr.t("settings-updates-manual");
                    self.note(&hint, self.ui.theme().text.muted);
                    let label = self.tr.t("settings-updates-open-page");
                    self.press_wide(
                        Control::UpdatesOpenPage,
                        &label,
                        Intent::UpdatesOpenPage,
                        wide,
                    );
                }
            }
            UpdateState::Confirming { version } => {
                let title = self
                    .tr
                    .t_args("settings-updates-new", &[("version", version.clone())]);
                self.heading(&title);
                let text = self.tr.t("settings-updates-confirm-live");
                self.note(&text, self.ui.theme().black_text);
                let label = self.tr.t("settings-updates-confirm");
                self.press_wide(
                    Control::UpdatesConfirm,
                    &label,
                    Intent::UpdatesConfirm,
                    wide,
                );
                let label = self.tr.t("settings-updates-cancel");
                self.press_wide(Control::UpdatesCancel, &label, Intent::UpdatesCancel, wide);
            }
            UpdateState::Downloading { percent } => {
                let text = match percent {
                    Some(percent) => self.tr.t_args(
                        "settings-updates-downloading",
                        &[("percent", percent.to_string())],
                    ),
                    None => self.tr.t("settings-updates-downloading-unknown"),
                };
                self.note(&text, self.ui.theme().text.primary);
            }
            UpdateState::Ready => {
                let text = self.tr.t("settings-updates-ready");
                self.note(&text, self.ui.theme().black_text);
                let label = self.tr.t("settings-updates-install-now");
                self.press_wide(
                    Control::UpdatesInstallNow,
                    &label,
                    Intent::UpdatesInstallNow,
                    wide,
                );
            }
        }
        let label = self.tr.t("settings-updates-auto");
        if self.switch(Control::UpdatesCheckOnOpen, &label, page.check_on_open) {
            self.out
                .intents
                .push(Intent::UpdatesCheckOnOpen(!page.check_on_open));
        }
    }

    fn emet(&mut self, page: &EmetIn) {
        self.emet_head(page);
        let heading = self.tr.t("emet-services");
        self.heading(&heading);
        if page.services.is_empty() {
            return;
        }
        let metrics = self.metrics;
        let tr = self.tr;
        let out = &mut *self.out;
        patmos_kit::scroll_y(self.ui, "emet-services", |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(patmos_kit::space::SM));
            let mut list = Form {
                ui,
                metrics,
                tr,
                out,
            };
            list.emet_services(page);
        });
    }

    fn emet_head(&mut self, page: &EmetIn) {
        let mut commit = false;
        let caption = self.tr.t("emet-base");
        let help = self.tr.t("emet-help");
        let hint = self.tr.t("emet-base-hint");
        let (text, done) = self.field(
            Control::EmetBase,
            &caption,
            Some(&help),
            &page.base_url,
            &hint,
            false,
            false,
        );
        commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::EmetBase(text));
        }
        let caption = self.tr.t("emet-token");
        let (text, done) = self.field(
            Control::EmetToken,
            &caption,
            None,
            &page.token,
            "",
            true,
            false,
        );
        commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::EmetToken(text));
        }
        let caption = self.tr.t("emet-church");
        let (text, done) = self.field(
            Control::EmetChurch,
            &caption,
            None,
            &page.church_id,
            "",
            false,
            false,
        );
        commit |= done;
        if let Some(text) = text {
            self.out.intents.push(Intent::EmetChurch(text));
        }
        if !page.status.is_empty() {
            self.note(&page.status, self.ui.theme().text.muted);
        }
        if !page.busy {
            let wide = self.form_w();
            let label = self.tr.t("emet-download");
            self.press_wide(Control::EmetDownload, &label, Intent::EmetDownload, wide);
            if page.chosen.is_some() {
                let label = self.tr.t("emet-media");
                self.press_wide(Control::EmetMedia, &label, Intent::EmetMedia, wide);
                let label = self.tr.t("emet-apply");
                self.press_wide(Control::EmetApply, &label, Intent::EmetApply, wide);
            }
        }
        if commit {
            self.out.intents.push(Intent::EmetCommit);
        }
    }

    fn emet_services(&mut self, page: &EmetIn) {
        let labels: Vec<&str> = page.services.iter().map(String::as_str).collect();
        if let Some(index) = self.pick(Control::EmetService, &labels, page.chosen, 1) {
            self.out.intents.push(Intent::EmetPick(index));
        }
    }

    fn diagnostics(&mut self, page: &DiagIn) {
        let heading = self.tr.t("settings-diag-timing");
        self.heading(&heading);
        self.note(&page.key_to_paint, self.ui.theme().text.primary);
        self.note(&page.frames, self.ui.theme().text.primary);
        self.note(&page.output_size, self.ui.theme().text.primary);
        let label = self.tr.t("stress");
        if self.switch(Control::Stress, &label, page.stress) {
            self.out.intents.push(Intent::Stress(!page.stress));
        }
        let heading = self.tr.t("settings-diag-log");
        self.heading(&heading);
        match &page.log_path {
            Some(path) => self.selectable(path),
            None => {
                let none = self.tr.t("settings-diag-no-log");
                self.note(&none, self.ui.theme().text.muted);
            }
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

    /// One frame of `page` in a body tall enough that nothing scrolls.
    fn render(ctx: &egui::Context, page: &Page, events: Vec<egui::Event>) -> Out {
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
                out = Some(body(ui, rect, metrics, &tr(), page));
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
            Page::Diagnostics(_) => Topic::Diagnostics,
            Page::Updates(_) => Topic::Updates,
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
            paired: vec![PairedPhone {
                id: 7,
                name: "Celular da Ana".to_owned(),
                seen: "há 3 min".to_owned(),
            }],
        })
    }

    fn links(remote_on: bool) -> ObsLinks {
        ObsLinks {
            remote_on,
            has_link: true,
            pages: vec![LinkPage {
                label: "Letra".to_owned(),
                urls: vec![
                    "http://igreja:7171/obs/lyrics?t=abc".to_owned(),
                    "http://192.168.0.5:7171/obs/lyrics?t=abc".to_owned(),
                ],
            }],
            keep_note: false,
            no_address: None,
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
            muted: false,
        })
    }

    #[test]
    fn the_phone_page_has_every_control_of_inventory_row_17_and_each_one_acts() {
        let on = controls_of(&phone(true));
        for control in [
            Control::PhoneSwitch,
            Control::PhoneNewCode,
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
            click(&phone(true), center(Control::PhoneNewCode)),
            [Intent::PhoneNewCode]
        );
        assert_eq!(
            click(&phone(true), cell(Control::PhoneAddress, 1, 1)),
            [Intent::PhoneAddress(1)]
        );
        assert_eq!(
            click(&phone(true), center(Control::PhoneRevoke(0))),
            [Intent::PhoneRevoke(7)]
        );

        let off = controls_of(&phone(false));
        assert!(off.contains(&Control::PhoneSwitch));
        assert!(
            !off.contains(&Control::PhoneNewCode) && !off.contains(&Control::PhoneAddress),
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
            Control::ObsCopy(0),
            Control::ObsCopy(1),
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
                "http://192.168.0.5:7171/obs/lyrics?t=abc".to_owned()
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

    #[test]
    fn the_output_page_picks_a_monitor_and_says_so_when_windowed() {
        let fullscreen = Page::Output(OutputIn {
            windowed: false,
            monitor: 1,
            lyric_fade_ms: 100,
            screens: vec![
                "Dell U2720Q · 1920×1080".to_owned(),
                "HDMI-1 · 1280×720".to_owned(),
            ],
        });
        let fullscreen_controls = controls_of(&fullscreen);
        assert!(fullscreen_controls.contains(&Control::OutputMonitor));
        assert!(fullscreen_controls.contains(&Control::LyricFade));
        assert_eq!(
            click(&fullscreen, cell(Control::OutputMonitor, 1, 1)),
            [Intent::OutputMonitor(1)]
        );
        let windowed = Page::Output(OutputIn {
            windowed: true,
            monitor: 0,
            lyric_fade_ms: 100,
            screens: vec!["Dell U2720Q · 1920×1080".to_owned()],
        });
        let windowed_controls = controls_of(&windowed);
        assert!(
            windowed_controls.contains(&Control::LyricFade),
            "the lyric fade stays editable when the output is windowed"
        );
        assert!(
            !windowed_controls.contains(&Control::OutputMonitor),
            "with --windowed there is no monitor to choose"
        );
    }

    #[test]
    fn the_diagnostics_page_has_the_stress_switch() {
        let page = Page::Diagnostics(DiagIn {
            key_to_paint: "Tecla→tela 4 ms".to_owned(),
            frames: "Saída: n/d".to_owned(),
            output_size: "Saída 1920×1080".to_owned(),
            stress: false,
            log_path: Some("/tmp/patmos/patmos.log".to_owned()),
        });
        assert_eq!(
            click(&page, center(Control::Stress)),
            [Intent::Stress(true)]
        );
    }

    fn updates(state: UpdateState) -> Page {
        Page::Updates(UpdatesIn {
            current: "0.4.0".to_owned(),
            state,
            check_on_open: true,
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
        page
    }

    fn plugins(on: bool) -> Page {
        Page::Plugins(PluginsIn {
            on,
            recipe: patmos_backdrop::Recipe::default(),
            started: std::time::Instant::now(),
            at: std::time::Instant::now(),
            scene: "Vazamentos de luz".to_owned(),
            brightness: 0.7,
            loop_fraction: 0.33,
            loop_seconds: 16.0,
            background: "#001b37".to_owned(),
            accent: "#d48c64".to_owned(),
            name: "Raios de luz".to_owned(),
            families: vec![
                "Marinho".to_owned(),
                "Azul".to_owned(),
                "Dourado".to_owned(),
                "Verde".to_owned(),
                "Violeta".to_owned(),
                "Neutro".to_owned(),
            ],
            family: 2,
            favorites_only: false,
            recipes: vec![
                "Raios de luz".to_owned(),
                "Brasas".to_owned(),
                "Vazio".to_owned(),
                "Vazio".to_owned(),
            ],
            filled: 2,
            chosen: Some(0),
            page_prev: false,
            page_next: true,
            can_favorite: true,
            favorite_on: false,
            live_name: "Raios de luz".to_owned(),
            export: ExportNote::Idle,
        })
    }

    #[test]
    fn the_plugins_page_keeps_the_designer_when_the_layer_is_off_and_puts_a_draft_live() {
        let on = plugins(true);
        let shown = controls_of(&on);
        for control in [
            Control::BackdropSwitch,
            Control::BackdropFamily,
            Control::BackdropRecipe,
            Control::BackdropSave,
            Control::BackdropUse,
            Control::BackdropExport,
            Control::BackdropSceneNext,
        ] {
            assert!(shown.contains(&control), "{control:?}");
        }
        assert_eq!(
            click(&on, center(Control::BackdropSwitch)),
            [Intent::BackdropSwitch(false)]
        );
        assert_eq!(
            click(&on, cell(Control::BackdropFamily, 3, 4)),
            [Intent::BackdropFamily(4)]
        );
        assert_eq!(
            click(&on, cell(Control::BackdropRecipe, 1, 1)),
            [Intent::BackdropPick(1)]
        );
        assert_eq!(
            click(&on, cell(Control::BackdropRecipe, 1, 2)),
            Vec::<Intent>::new(),
            "an empty library slot is not a recipe"
        );
        assert_eq!(
            click(&on, center(Control::BackdropSave)),
            [Intent::BackdropSave]
        );
        assert_eq!(
            click(&on, center(Control::BackdropUse)),
            [Intent::BackdropUse]
        );
        let off = controls_of(&plugins(false));
        assert!(off.contains(&Control::BackdropSwitch));
        assert!(off.contains(&Control::BackdropSave));
        assert!(off.contains(&Control::BackdropUse));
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
        assert_eq!(phone_status(&tr, false, 3), "Remoto desligado");
        let on = phone_status(&tr, true, 2);
        assert!(on.contains('2') && on.starts_with("Remoto ligado"), "{on}");
        assert_eq!(
            tone_color(&patmos_kit::Theme::patmos(), Tone::Warning),
            patmos_kit::Theme::patmos().black_text,
            "a warning uses the warning colour"
        );
    }

    fn emet_page() -> Page {
        Page::Emet(EmetIn {
            base_url: "https://emet.verdadeigreja.com".to_owned(),
            token: "segredo".to_owned(),
            church_id: "1".to_owned(),
            services: vec![
                "Domingo · 2026-12-20 13:00".to_owned(),
                "Cedo · 2026-12-20 09:00".to_owned(),
            ],
            chosen: Some(0),
            busy: false,
            status: "Baixando…".to_owned(),
        })
    }

    #[test]
    fn the_emet_page_downloads_lyrics_and_puts_the_chosen_service_on_the_roteiro() {
        let page = emet_page();
        let shown = controls_of(&page);
        for control in [
            Control::EmetBase,
            Control::EmetToken,
            Control::EmetChurch,
            Control::EmetDownload,
            Control::EmetMedia,
            Control::EmetApply,
            Control::EmetService,
        ] {
            assert!(shown.contains(&control), "{control:?}");
        }
        assert_eq!(
            click(&page, center(Control::EmetDownload)),
            [Intent::EmetDownload]
        );
        assert_eq!(
            click(&page, center(Control::EmetMedia)),
            [Intent::EmetMedia]
        );
        assert_eq!(
            click(&page, center(Control::EmetApply)),
            [Intent::EmetApply]
        );
        assert_eq!(
            click(&page, cell(Control::EmetService, 1, 1)),
            [Intent::EmetPick(1)]
        );

        let mut waiting = emet_page();
        let Page::Emet(inner) = &mut waiting else {
            unreachable!("emet");
        };
        inner.busy = true;
        let busy = controls_of(&waiting);
        assert!(!busy.contains(&Control::EmetDownload));
        assert!(!busy.contains(&Control::EmetMedia));
        assert!(!busy.contains(&Control::EmetApply));

        let mut none = emet_page();
        let Page::Emet(inner) = &mut none else {
            unreachable!("emet");
        };
        inner.chosen = None;
        let idle = controls_of(&none);
        assert!(!idle.contains(&Control::EmetApply));
        assert!(!idle.contains(&Control::EmetMedia));
    }

    /// One frame of `page` in the real topic body of a window of `size`, in `language`; returns how
    /// far the scroll area overflows (zero or less: nothing scrolls).
    fn overflow_in(language: &str, size: Vec2, page: &Page) -> f32 {
        let (rect, metrics) = super::super::shell::body_for(size, topic_of(page).span());
        let tr = Tr::new(language);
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
                    let _ = body(ui, rect, metrics, &tr, page);
                },
            )
            .drop_without_applying_deltas();
            last = patmos_kit::scroll_overflow(&ctx);
        }
        last
    }

    #[test]
    fn no_settings_page_scrolls_at_1280_by_680_or_at_the_smallest_scale_in_both_languages() {
        let pages = [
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
                    screens: vec![
                        "Dell UltraSharp U2720Q · 3840×2160".to_owned(),
                        "HDMI-1 · 1920×1080".to_owned(),
                    ],
                }),
            ),
            (
                "output windowed",
                Page::Output(OutputIn {
                    windowed: true,
                    monitor: 0,
                    lyric_fade_ms: 2000,
                    screens: vec![
                        "Dell UltraSharp U2720Q · 3840×2160".to_owned(),
                        "HDMI-1 · 1920×1080".to_owned(),
                    ],
                }),
            ),
            (
                "diagnostics",
                Page::Diagnostics(DiagIn {
                    key_to_paint: "Tecla→tela 4 ms".to_owned(),
                    frames: "Saída: n/d".to_owned(),
                    output_size: "Saída 1920×1080".to_owned(),
                    stress: false,
                    log_path: Some("/tmp/patmos/patmos.log".to_owned()),
                }),
            ),
            ("updates", updates(available(true))),
            ("plugins", plugins(true)),
            ("plugins off", plugins(false)),
            ("plugins export", plugins_export()),
            ("emet", emet_page()),
        ];
        for language in ["pt-BR", "en"] {
            for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
                for (name, page) in &pages {
                    let over = overflow_in(language, size, page);
                    assert!(
                        over <= 0.5,
                        "{name} {language} {size:?} overflows by {over}"
                    );
                }
            }
        }
    }
}
