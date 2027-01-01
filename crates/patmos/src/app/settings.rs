//! The "Configurações" pages of the new interface: what each page shows, and what
//! its controls do. The drawing is `view/settings.rs`; phone, OBS and sound state live in
//! their own modules, which add the methods used here.

use eframe::egui;
use patmos_library::Library;

use crate::i18n::Tr;
use crate::monitors::Screen;

use super::view::{self, Topic};
use super::{PatmosApp, shared::with_shared};

/// Library key for the output screen index, stored as a decimal string.
const OUTPUT_MONITOR: &str = "output_monitor";

/// Library key for the output screen itself (device, name and size), so that it is found again
/// when the system lists the screens in another order.
const OUTPUT_MONITOR_SCREEN: &str = "output_monitor_screen";

/// Library key for "Só no Programa": "1" while it is chosen.
const OUTPUT_PROGRAM_ONLY: &str = "output_program_only";

pub(crate) fn saved_program_only(library: &Library) -> bool {
    match library.setting(OUTPUT_PROGRAM_ONLY) {
        Ok(value) => value.as_deref() == Some("1"),
        Err(err) => {
            log::warn!("{OUTPUT_PROGRAM_ONLY}: {err}");
            false
        }
    }
}

/// The stored output screen's identity, or `None` when it was never stored or is unreadable.
pub(crate) fn saved_output_screen(library: &Library) -> Option<crate::monitors::Screen> {
    match library.setting(OUTPUT_MONITOR_SCREEN) {
        Ok(value) => value.and_then(|value| crate::monitors::Screen::from_setting(&value)),
        Err(err) => {
            log::warn!("{OUTPUT_MONITOR_SCREEN}: {err}");
            None
        }
    }
}

/// The stored output screen, or `None` when the key is missing or not a [`usize`].
pub(crate) fn saved_output_monitor(library: &Library) -> Option<usize> {
    match library.setting(OUTPUT_MONITOR) {
        Ok(None) => None,
        Ok(Some(value)) => match value.parse() {
            Ok(index) => Some(index),
            Err(_) => {
                log::warn!("output_monitor: {value:?} is not a monitor index");
                None
            }
        },
        Err(err) => {
            log::warn!("output_monitor: {err}");
            None
        }
    }
}

impl PatmosApp {
    /// Chooses "Só no Programa", or leaves it, and keeps the choice for the next launch.
    pub(in crate::app) fn set_program_only(&mut self, on: bool) {
        if self.program_only_chosen == on {
            return;
        }
        self.program_only_chosen = on;
        if on {
            self.size_like_saved_screen();
        }
        let stored = super::lock_library(&self.library)
            .set_setting(OUTPUT_PROGRAM_ONLY, if on { "1" } else { "0" });
        if let Err(err) = stored {
            self.notice.problem(super::library_notice(&self.tr, &err));
        }
    }

    /// With no output window, nothing reports a size: lay out as on the church's screen, so
    /// Programa breaks lines the way the projector would. 1920 × 1080 when none was chosen.
    pub(in crate::app) fn size_like_saved_screen(&self) {
        let size = self
            .saved_screen
            .as_ref()
            .map(|screen| [screen.width, screen.height]);
        with_shared(&self.shared, |shared| shared.output_size = size);
    }

    /// What the Configurações menu marks.
    pub(super) fn settings_marks(&mut self) -> view::Marks {
        let alert = self.settings_nav().alert();
        view::Marks {
            phone: self.phone_mark(),
            obs_warning: self.obs_warning(),
            update: self.update_mark(),
            alert,
        }
    }

    /// The grouped list: the open row, and the status each row already knows.
    pub(super) fn settings_nav(&mut self) -> view::Nav {
        let chosen = self
            .floating
            .topic()
            .and_then(view::row_of)
            .unwrap_or(view::SettingsRow::Output);
        let mut marks = std::array::from_fn(|_| view::RowMark::off());
        marks[view::SettingsRow::Output.index()] = self.output_row();
        marks[view::SettingsRow::Obs.index()] = self.obs_row();
        marks[view::SettingsRow::Updates.index()] = self.updates_row();
        view::Nav { chosen, marks }
    }

    pub(in crate::app) fn output_row(&self) -> view::RowMark {
        if self.projector_gone() {
            return view::RowMark {
                word: Some(self.tr.t("settings-row-no-projector")),
                status: view::Status::Broken,
            };
        }
        view::RowMark::off()
    }

    fn obs_row(&self) -> view::RowMark {
        if !self.obs_warning() {
            return view::RowMark::off();
        }
        view::RowMark {
            word: Some(self.tr.t("settings-row-obs-down")),
            status: view::Status::Broken,
        }
    }

    fn updates_row(&self) -> view::RowMark {
        let word = match self.updates_page().state {
            view::UpdateState::Available { .. }
            | view::UpdateState::Confirming { .. }
            | view::UpdateState::Downloading { .. }
            | view::UpdateState::Ready => "settings-row-updates-new",
            view::UpdateState::Failed(_) => "settings-row-updates-failed",
            view::UpdateState::Checking | view::UpdateState::Idle | view::UpdateState::UpToDate => {
                return view::RowMark::off();
            }
        };
        view::RowMark {
            word: Some(self.tr.t(word)),
            status: view::Status::Look,
        }
    }

    /// The test pattern lasts only while Telas, or the first steps, are open and the output window is shown.
    /// Clearing it asks the output window to paint again, so a still slide changes at once.
    pub(super) fn settle_test_pattern(&mut self, ctx: &egui::Context) {
        let on_page = matches!(self.floating.topic(), Some(Topic::Output | Topic::Settings))
            || self.start_shown();
        if !on_page || self.program_only() || !super::projection_shown(self.projection_toggles) {
            let was_on = with_shared(&self.shared, |shared| {
                let was_on = shared.test_pattern;
                shared.test_pattern = false;
                was_on
            });
            if was_on {
                ctx.request_repaint_of(self.output_id);
            }
        }
    }

    fn language_page(&self) -> view::LanguageIn {
        view::LanguageIn {
            selected: view::LANGUAGES
                .iter()
                .position(|(lang, _)| *lang == self.language)
                .unwrap_or(0),
            restart: self.language != self.tr.lang(),
        }
    }

    /// The page for the open topic, or `None` when that topic has no page yet.
    pub(super) fn settings_page(&mut self, ctx: &egui::Context) -> Option<view::SettingsPage> {
        Some(match self.floating.topic()? {
            Topic::Phone => view::SettingsPage::Phone(self.phone_page(ctx)),
            Topic::Obs => view::SettingsPage::Obs(self.obs_page(ctx)),
            Topic::Sound => view::SettingsPage::Sound(self.sound_page(ctx)),
            Topic::Output | Topic::Settings => {
                let listed = if self.screens.is_empty() {
                    crate::monitors::screens()
                } else {
                    self.screens.clone()
                };
                let screens = listed
                    .iter()
                    .enumerate()
                    .map(|(index, screen)| view::OutputScreen {
                        name: if screen.name.is_empty() {
                            format!("Monitor {}", index + 1)
                        } else {
                            screen.name.clone()
                        },
                        width: screen.width,
                        height: screen.height,
                    })
                    .collect();
                let (monitor, test_on) =
                    with_shared(&self.shared, |shared| (shared.monitor, shared.test_pattern));
                view::SettingsPage::Output(view::OutputIn {
                    windowed: self.windowed,
                    monitor,
                    lyric_fade_ms: self.ui.state.lyric_fade_ms,
                    lyric_smooth: self.ui.state.lyric_smooth,
                    screens,
                    test_on,
                    output_open: !self.program_only()
                        && super::projection_shown(self.projection_toggles),
                    program_only: self.program_only(),
                    resume_live: self.ui.state.resume_live,
                })
            }
            Topic::Language => view::SettingsPage::Language(self.language_page()),
            Topic::Updates => view::SettingsPage::Updates(self.updates_page()),
            Topic::Backup => view::SettingsPage::Backup(self.backup_page()),
            Topic::Plugins => view::SettingsPage::Plugins(Box::new(self.plugins_page(ctx))),
            Topic::Emet => view::SettingsPage::Emet(self.emet_page()),
            _ => return None,
        })
    }

    /// Applies what the pages asked for.
    pub(super) fn apply_settings(
        &mut self,
        ctx: &egui::Context,
        intents: Vec<view::SettingsIntent>,
    ) {
        use view::SettingsIntent as Intent;
        for intent in intents {
            if intent == Intent::SettingsUndo {
                self.undo_setting(ctx);
                continue;
            }
            let before = self.settings_now(&intent);
            let asked = before.is_some().then(|| intent.clone());
            if self.remote_intent(ctx, &intent)
                || self.obs_intent(ctx, &intent)
                || self.sound_intent(&intent, ctx)
                || self.updates_intent(ctx, &intent)
                || self.emet_intent(ctx, &intent)
            {
                if let (Some(asked), Some(before)) = (asked, before) {
                    self.keep_setting(&asked, before);
                }
                continue;
            }
            let kept = (self.backdrop.editing() && intent != Intent::BackdropUndo).then(|| {
                let group = match intent {
                    Intent::BackdropLayerAmount(_) => Some("LayerAmount"),
                    Intent::BackdropLayerZoom(_) => Some("LayerZoom"),
                    Intent::BackdropLayerSeed(_) => Some("LayerSeed"),
                    Intent::BackdropLayerHue(_) => Some("LayerHue"),
                    Intent::BackdropLayerSat(_) => Some("LayerSat"),
                    Intent::BackdropLayerSpeed(_) => Some("LayerSpeed"),
                    Intent::BackdropBrightness(_) => Some("Brightness"),
                    Intent::BackdropSpeed(_) => Some("Speed"),
                    Intent::BackdropVignette(_) => Some("Vignette"),
                    Intent::BackdropGrain(_) => Some("Grain"),
                    Intent::BackdropPickerColor(_) => Some("PickerColor"),
                    Intent::BackdropPickerText(_) => Some("PickerText"),
                    Intent::BackdropOtherText(_) => Some("OtherText"),
                    _ => None,
                }
                .map(|name| (name, self.backdrop.chosen_layer()));
                (self.backdrop.draft_snapshot(), group)
            });
            match intent {
                Intent::BackupSave => self.ask_backup_file(),
                Intent::BackupRestore => self.ask_restore_file(),
                Intent::LyricFade(text) => {
                    if let Some(ms) = super::ui_state::lyric_fade_from_field(text.as_str()) {
                        self.ui.state.lyric_fade_ms = ms;
                    }
                    let leg = self.ui.state.lyric_leg_ms();
                    with_shared(&self.shared, |shared| shared.lyric_fade_ms = leg);
                }
                Intent::LyricFadeMs(ms) => {
                    if ms <= 2000 {
                        self.ui.state.lyric_fade_ms = ms;
                    }
                    let leg = self.ui.state.lyric_leg_ms();
                    with_shared(&self.shared, |shared| shared.lyric_fade_ms = leg);
                }
                Intent::LyricSmooth(on) => {
                    self.ui.state.lyric_smooth = on;
                    let leg = self.ui.state.lyric_leg_ms();
                    with_shared(&self.shared, |shared| shared.lyric_fade_ms = leg);
                }
                Intent::OutputTest(on) => {
                    if !self.program_only() && super::projection_shown(self.projection_toggles) {
                        with_shared(&self.shared, |shared| shared.test_pattern = on);
                        ctx.request_repaint_of(self.output_id);
                    }
                }
                Intent::Language(index) => {
                    if let Some((lang, _)) = view::LANGUAGES.get(index) {
                        self.language = (*lang).to_owned();
                        self.writer
                            .set_setting(crate::language::KEY, self.language.clone());
                    }
                }
                Intent::OutputProgramOnly => {
                    if !self.windowed {
                        self.set_program_only(true);
                    }
                }
                Intent::ResumeLive(on) => self.ui.state.resume_live = on,
                Intent::OutputMonitor(index) => {
                    // A windowed output is moved by hand, and `SetMonitor` would make it
                    // fullscreen. In fullscreen, changing `shared.monitor` moves the output
                    // on the next frame, and the index is kept for the next launch.
                    if !self.windowed {
                        self.set_program_only(false);
                        with_shared(&self.shared, |shared| shared.monitor = index);
                        let listed = if self.screens.is_empty() {
                            crate::monitors::screens()
                        } else {
                            self.screens.clone()
                        };
                        self.saved_screen = listed.get(index).cloned();
                        let screen = listed.get(index).map(Screen::to_setting);
                        let mut library = super::lock_library(&self.library);
                        let stored = library
                            .set_setting(OUTPUT_MONITOR, &index.to_string())
                            .and_then(|()| match &screen {
                                Some(screen) => library.set_setting(OUTPUT_MONITOR_SCREEN, screen),
                                None => Ok(()),
                            });
                        drop(library);
                        if let Err(err) = stored {
                            self.notice.problem(super::library_notice(&self.tr, &err));
                        }
                    }
                }
                Intent::BackdropOff => {
                    self.backdrop.set_on(false);
                    self.store_backdrop();
                }
                Intent::BackdropFilter(index) => {
                    self.backdrop.set_filter(index);
                    self.store_backdrop();
                }
                Intent::BackdropNew => self.backdrop.new_background(),
                Intent::BackdropTile(id) => {
                    if self.backdrop.click_tile(id) {
                        self.set_background_override(None, ctx);
                        self.store_backdrop();
                        self.asked_background_on_air(ctx);
                    }
                }
                Intent::BackdropSwatch(slot, index) => self.backdrop.pick(slot, index),
                Intent::BackdropOther(slot) => self.backdrop.ask_other(slot),
                Intent::BackdropOtherText(text) => self.backdrop.type_other(text),
                Intent::BackdropOtherAnswer(confirm) => self.backdrop.answer_other(confirm),
                Intent::BackdropScheme(index) => self.backdrop.apply_scheme(index),
                Intent::BackdropPickerColor(hex) => self.backdrop.set_picker_color(&hex),
                Intent::BackdropPickerText(text) => self.backdrop.type_picker(text),
                Intent::BackdropPickerClose => self.backdrop.close_picker(),
                Intent::BackdropUse => {
                    if !self.backdrop.live_and_unchanged() {
                        let name = self.backdrop_stored_name();
                        self.backdrop.put_live(&name);
                        self.store_backdrop();
                    }
                    self.set_background_override(None, ctx);
                    self.asked_background_on_air(ctx);
                }
                Intent::BackdropEdit(id) => self.backdrop.open_editor(id),
                Intent::BackdropBack => self.backdrop.close_editor(),
                Intent::BackdropFavorite(id) => {
                    self.backdrop.toggle_favorite(id);
                    self.store_backdrop();
                }
                Intent::BackdropDelete(id) => self.backdrop.ask_delete(id),
                Intent::BackdropDeleteAnswer(confirm) => {
                    let asked = self.backdrop.deleting().filter(|_| confirm);
                    let kept = asked.and_then(|id| self.capture_look(id));
                    self.backdrop.answer_delete(confirm);
                    self.store_backdrop();
                    self.drop_deleted_looks(ctx);
                    if let Some(kept) = kept
                        && asked.is_some_and(|id| !self.backdrop.has_look(id))
                    {
                        self.offer_look_undo(kept);
                    }
                }
                Intent::BackdropMovement { index, scene } => {
                    self.backdrop.set_movement(index, scene);
                }
                Intent::BackdropAddMovement => self.backdrop.add_movement(),
                Intent::BackdropRemoveMovement(index) => self.backdrop.remove_movement(index),
                Intent::BackdropChooseMovement(index) => self.backdrop.choose_movement(index),
                Intent::BackdropLayerAmount(value) => self.backdrop.set_layer_amount(value),
                Intent::BackdropLayerZoom(value) => self.backdrop.set_layer_zoom(value),
                Intent::BackdropLayerSeed(value) => self.backdrop.set_layer_seed(value),
                Intent::BackdropLayerHue(value) => self.backdrop.set_layer_hue(value),
                Intent::BackdropLayerSat(value) => self.backdrop.set_layer_sat(value),
                Intent::BackdropLayerSpeed(value) => self.backdrop.set_layer_speed(value),
                Intent::BackdropBrightness(value) => self.backdrop.set_brightness(value),
                Intent::BackdropSpeed(value) => self.backdrop.set_loop_seconds(value),
                Intent::BackdropVignette(value) => self.backdrop.set_vignette(value),
                Intent::BackdropGrain(value) => self.backdrop.set_grain(value),
                Intent::BackdropTab(index) => {
                    use crate::backdrop::EditorTab;
                    self.backdrop.set_editor_tab(match index {
                        view::FUNDO_TAB_COLOURS => EditorTab::Colours,
                        view::FUNDO_TAB_SETTINGS => EditorTab::Basico,
                        view::FUNDO_TAB_PALETTES => EditorTab::Cores,
                        view::FUNDO_TAB_LAYERS => EditorTab::Camadas,
                        _ => EditorTab::Start,
                    });
                }
                Intent::BackdropLyrics(on) => self.backdrop.set_lyrics(on),
                Intent::BackdropBpm(text) => self.backdrop.type_bpm(text),
                Intent::BackdropBpmCommit => self.backdrop.commit_bpm(),
                Intent::BackdropBeats(text) => self.backdrop.type_beats(text),
                Intent::BackdropBeatsCommit => self.backdrop.commit_beats(),
                Intent::BackdropTap => self.backdrop.tap_preview(),
                Intent::BackdropModelos => self.backdrop.open_modelos(),
                Intent::BackdropModelosBack => self.backdrop.close_modelos(),
                Intent::BackdropModelosSearch(text) => self.backdrop.set_modelos_search(text),
                Intent::BackdropKeepColours(on) => self.backdrop.set_keep_colours(on),
                Intent::BackdropModelosVisible(indices) => {
                    self.backdrop.see_modelos(&indices);
                    self.backdrop.ask_modelo_stills();
                }
                Intent::BackdropApplyModelo(index) => self.backdrop.apply_modelo(index),
                Intent::BackdropLock(group, on) => self.backdrop.set_lock(group, on),
                Intent::BackdropSortear => {
                    let since = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
                    self.backdrop.sortear(since.subsec_nanos().into());
                }
                Intent::BackdropUndo => {
                    self.backdrop.undo_draft();
                }
                Intent::BackdropNameEdit(editing) => {
                    let name = editing.then(|| self.backdrop_shown_name());
                    self.backdrop.set_name_edit(name);
                }
                Intent::BackdropNameText(text) => self.backdrop.set_name_edit(Some(text)),
                Intent::BackdropName(text) => {
                    let current = self.backdrop_default_name();
                    if text.trim() == current.trim() {
                        self.backdrop.clear_typed_name();
                    } else {
                        self.backdrop.set_typed_name(text);
                    }
                }
                Intent::BackdropSave => {
                    let name = self.backdrop.typed_name().unwrap_or_default().to_owned();
                    if self.backdrop.overwrite(&name) {
                        self.store_backdrop();
                    }
                }
                Intent::BackdropSaveNew => {
                    // The shown name, translated: a stock look's copy is "Raios de luz 2",
                    // never a key with a number after it.
                    let name = self.backdrop_shown_name();
                    self.backdrop.save_as_new(&name);
                    self.store_backdrop();
                    if self.fundo_sheet {
                        self.show_saved_look();
                    }
                }
                Intent::BackdropMake(make) => self.make_from_fundo_page(make),
                Intent::BackdropEditorUse => {
                    let name = self.backdrop_stored_name();
                    self.backdrop.put_live(&name);
                    self.store_backdrop();
                }
                Intent::BackdropExport(id) => {
                    if self.backdrop.arm_export(id) {
                        let stored = self.backdrop.armed_name().unwrap_or_default().to_owned();
                        let shown = match id {
                            Some(_) => display_name(&self.tr, &stored),
                            None => self.backdrop_shown_name(),
                        };
                        self.backdrop.set_armed_name(shown);
                    }
                }
                Intent::BackdropExportSize(index) => {
                    let projector =
                        with_shared(&self.shared, |shared| shared.output_size.is_some());
                    if index != 5 || projector {
                        self.backdrop.set_export_size_index(index);
                        self.store_backdrop();
                    }
                }
                Intent::BackdropExportFps(index) => {
                    self.backdrop.set_export_fps_index(index);
                    self.store_backdrop();
                }
                Intent::BackdropExportFormat(index) => {
                    self.backdrop.set_export_format_index(index);
                    self.store_backdrop();
                }
                Intent::BackdropExportCancel => self.backdrop.close_export_card(),
                Intent::BackdropExportGo => {
                    if self.backdrop.export_card() {
                        let shown = self.backdrop.armed_name().unwrap_or_default().to_owned();
                        let shown = if shown.is_empty() {
                            self.backdrop_shown_name()
                        } else {
                            shown
                        };
                        let format = self.backdrop.export_format();
                        self.open_file_dialog(super::file_dialog::DialogRequest::ExportBackdrop {
                            title: self.tr.t("plugins-export-title"),
                            file_name: crate::backdrop::export_file_name_for(&shown, format),
                            filter_name: self.tr.t("plugins-export-filter"),
                            extension: format.extension().to_owned(),
                        });
                    }
                }
                Intent::RevealLog => {
                    if let Some(path) = &self.log_path
                        && let Err(err) = crate::reveal::show_in_folder(path)
                    {
                        log::warn!("reveal the log file: {err}");
                    }
                }
                Intent::Copy(text) => ctx.copy_text(text),
                Intent::Open(topic) => self.floating.open_topic(topic),
                _ => {}
            }
            if let Some((before, group)) = kept
                && self.backdrop.editing()
            {
                self.backdrop.keep_change(before, group);
            }
            if let (Some(asked), Some(before)) = (asked, before) {
                self.keep_setting(&asked, before);
            }
        }
        if !ctx.input(|input| input.pointer.any_down()) && !ctx.text_edit_focused() {
            self.backdrop.end_change_group();
            self.end_setting_drag();
        }
        // A field edited in the OBS page is saved when the page closes, too.
        if self.floating.topic() != Some(Topic::Obs) {
            self.commit_obs_pages();
        }
    }

    /// Every look of the book with its still, for the Fundos strip.
    pub(super) fn strip_looks(&mut self, ctx: &egui::Context) -> Vec<view::FundoTile> {
        if self.backdrop.stills.poll(ctx) {
            ctx.request_repaint();
        }
        self.fundo_tiles(self.backdrop.all_tiles())
    }

    fn fundo_tiles(&mut self, looks: Vec<crate::backdrop::Tile>) -> Vec<view::FundoTile> {
        looks
            .into_iter()
            .map(|tile| view::FundoTile {
                picture: match self.backdrop.stills.get(&tile.recipe) {
                    Some(texture) => view::FundoPicture::Still(texture),
                    None => view::fundo_stand(&tile.recipe),
                },
                id: tile.id,
                name: display_name(&self.tr, &tile.stored_name),
                favorite: tile.favorite,
                live: tile.live,
                selected: tile.selected,
            })
            .collect()
    }

    pub(super) fn plugins_page(&mut self, ctx: &egui::Context) -> view::PluginsIn {
        use crate::backdrop::Slot;
        if self.backdrop.stills.poll(ctx) {
            ctx.request_repaint();
        }
        let en = self.tr.lang() == "en";
        let now = std::time::Instant::now();
        let (started, at) = self.backdrop.draft_clock(now);
        let draft = self.backdrop.draft().clone();
        let tiles = self.fundo_tiles(self.backdrop.tiles());
        let modelos = self.modelos_page();
        let starts = if self.backdrop.editing() {
            self.style_starts(&draft)
        } else {
            Vec::new()
        };
        let sets = if self.backdrop.editing() {
            self.colour_sets(&draft)
        } else {
            Vec::new()
        };
        let featured = if self.backdrop.editing() {
            self.featured_looks()
        } else {
            Vec::new()
        };
        let tr = &self.tr;
        let editor = self.backdrop.editing().then(|| view::FundoEditor {
            featured,
            sets,
            locks: self.backdrop.locks(),
            saved: !self.backdrop.changed(),
            title: tr.t(if modelos.is_some() {
                "fundo-title-styles"
            } else {
                match self.backdrop.editor_tab() {
                    crate::backdrop::EditorTab::Start | crate::backdrop::EditorTab::Colours
                        if self.backdrop.selected().is_none() =>
                    {
                        "fundo-new-name"
                    }
                    crate::backdrop::EditorTab::Start | crate::backdrop::EditorTab::Colours => {
                        "fundo-title-edit"
                    }
                    _ => "fundo-title-more",
                }
            }),
            starts,
            name_edit: self.backdrop.name_edit().map(str::to_owned),
            colours: std::array::from_fn(|index| view::fundo_color(&draft.colors[index])),
            colour_name: match self
                .backdrop
                .scheme()
                .and_then(|index| patmos_backdrop::PALETTES.get(index))
            {
                Some(palette) => (if en { palette.en } else { palette.pt }).to_owned(),
                None => tr.t("fundo-custom-colours"),
            },
            style_name: scene_name(tr, draft.scene),
            scenes: (0..patmos_backdrop::SCENES.len() as u32)
                .map(|index| scene_name(tr, index))
                .collect(),
            movements: draft
                .movements()
                .into_iter()
                .map(|scene| scene as usize)
                .collect(),
            chosen_movement: self.backdrop.chosen_movement(),
            amount: self.backdrop.layer_amount(),
            zoom: self.backdrop.layer_zoom(),
            seed: self.backdrop.layer_seed(),
            hue: self.backdrop.layer_hue(),
            sat: self.backdrop.layer_sat(),
            layer_speed: self.backdrop.layer_speed(),
            brightness: draft.brightness,
            loop_seconds: self.backdrop.loop_seconds(),
            bpm: self.backdrop.bpm_text().to_owned(),
            beats: self.backdrop.beats_text().to_owned(),
            vignette: draft.vignette,
            grain: draft.grain,
            tab: match self.backdrop.editor_tab() {
                crate::backdrop::EditorTab::Start => view::FUNDO_TAB_START,
                crate::backdrop::EditorTab::Colours => view::FUNDO_TAB_COLOURS,
                crate::backdrop::EditorTab::Basico => view::FUNDO_TAB_SETTINGS,
                crate::backdrop::EditorTab::Cores => view::FUNDO_TAB_PALETTES,
                crate::backdrop::EditorTab::Camadas => view::FUNDO_TAB_LAYERS,
            },
            lyrics: self.backdrop.lyrics(),
            output_size: with_shared(&self.shared, |shared| shared.output_size),
            template: match self.live {
                Some(live) => self.look_of(Some(live)).template,
                None => self.selection_template().template,
            },
            name: self.backdrop_shown_name(),
            live: self.backdrop.on
                && self.backdrop.selected().is_some()
                && self.backdrop.live_name().as_deref() == self.backdrop.selected_name(),
            can_overwrite: self.backdrop.can_overwrite(),
            can_undo: self.backdrop.can_undo(),
        });
        let mut filters = vec![tr.t("fundo-all"), tr.t("plugins-favorites")];
        filters.extend(
            patmos_backdrop::Family::ALL
                .iter()
                .map(|family| tr.t(family_key(*family))),
        );
        let words = |swatches: &[patmos_backdrop::Swatch]| {
            swatches
                .iter()
                .map(|swatch| (if en { swatch.en } else { swatch.pt }).to_owned())
                .collect::<Vec<_>>()
        };
        let colors = |swatches: &[patmos_backdrop::Swatch]| {
            swatches
                .iter()
                .map(|swatch| view::fundo_color(swatch.hex))
                .collect::<Vec<_>>()
        };
        view::PluginsIn {
            on: self.backdrop.on,
            live_name: self
                .backdrop
                .live_name()
                .map(|name| display_name(tr, &name)),
            filter: self.backdrop.filter(),
            filters,
            tiles,
            preview: view::FundoPicture::Moving {
                recipe: draft,
                started,
                at,
            },
            quick: view::FundoQuick {
                title: self.backdrop_shown_name(),
                field: self.backdrop.swatch(Slot::Field),
                light: self.backdrop.swatch(Slot::Light),
                changed: self.backdrop.changed(),
                live_unchanged: self.backdrop.live_and_unchanged(),
            },
            editor,
            modelos,
            in_sheet: self.floating.sheet() == Some(view::Sheet::Fundo),
            fields: colors(&patmos_backdrop::FIELDS),
            field_names: words(&patmos_backdrop::FIELDS),
            lights: colors(&patmos_backdrop::LIGHTS),
            light_names: words(&patmos_backdrop::LIGHTS),
            scheme: self.backdrop.scheme(),
            export: match self.backdrop.export_status() {
                crate::backdrop::ExportStatus::Idle if !self.backdrop.can_export => {
                    view::ExportNote::Unavailable
                }
                crate::backdrop::ExportStatus::Idle => view::ExportNote::Idle,
                crate::backdrop::ExportStatus::Running(percent) => {
                    view::ExportNote::Running(percent)
                }
                crate::backdrop::ExportStatus::Done => view::ExportNote::Done,
                crate::backdrop::ExportStatus::Failed(id) => view::ExportNote::Failed(id),
            },
            export_card: self.backdrop.export_card().then_some({
                let projector = with_shared(&self.shared, |shared| shared.output_size.is_some());
                view::FundoExportCard {
                    size: self.backdrop.shown_export_size_index(projector),
                    fps: self.backdrop.export_fps_index(),
                    format: self.backdrop.export_format_index(),
                    projector,
                }
            }),
            other: self.backdrop.other().map(|(slot, text)| view::FundoOther {
                slot: *slot,
                text: text.clone(),
                valid: crate::backdrop::is_hex(text),
            }),
            picker: self.backdrop.picker().map(|(slot, hex)| {
                let colour = patmos_kit::parse_hex(hex).unwrap_or_else(|| {
                    patmos_kit::parse_hex(&self.backdrop.draft().colors[slot.color_index()])
                        .unwrap_or([0, 0, 0])
                });
                view::FundoPicker {
                    slot: *slot,
                    colour,
                    hex: hex.clone(),
                }
            }),
            delete: self.backdrop.deleting().map(|id| {
                let name = self.backdrop.entry_name(id).unwrap_or_default();
                let worn = self.item_looks.values().any(|look| *look == id)
                    || self
                        .song_backgrounds
                        .values()
                        .any(|own| *own == patmos_library::SongBackground::Look(id));
                (id, display_name(tr, name), worn)
            }),
            menu: None,
        }
    }

    /// The first screen's styles: six movements in the draft's colours. The draft's own takes
    /// the last place when it is not among them. Their settings are fixed, so a slider does not
    /// ask for new pictures.
    fn style_starts(&mut self, draft: &patmos_backdrop::Recipe) -> Vec<view::FundoStyle> {
        let mut scenes: Vec<u32> = (0..6).collect();
        if !scenes.contains(&draft.scene) {
            scenes[5] = draft.scene;
        }
        let Some(preset) = patmos_backdrop::presets().first() else {
            return Vec::new();
        };
        scenes
            .into_iter()
            .map(|scene| {
                let mut recipe = preset.recipe();
                recipe.colors = draft.colors.clone();
                recipe.overlays.clear();
                recipe.set_movement(0, scene);
                view::FundoStyle {
                    scene: scene as usize,
                    name: scene_name(&self.tr, scene),
                    on: scene == draft.scene,
                    picture: match self.backdrop.style_picture(&recipe) {
                        Some(texture) => view::FundoPicture::Still(texture),
                        None => view::fundo_stand(&recipe),
                    },
                }
            })
            .collect()
    }

    /// The first screen's colours on the draft's movement: five schemes, with the draft's own
    /// colours taking a place when they are not among them.
    fn colour_sets(&mut self, draft: &patmos_backdrop::Recipe) -> Vec<view::FundoColours> {
        let en = self.tr.lang() == "en";
        let mine = self.backdrop.scheme();
        // Spread over the list: neighbours there are shades of one another.
        let count = patmos_backdrop::PALETTES.len();
        let mut sets: Vec<Option<usize>> = (0..count)
            .step_by((count / 5).max(1))
            .take(5)
            .map(Some)
            .collect();
        match mine {
            Some(index) if !sets.contains(&mine) => {
                sets.pop();
                sets.push(Some(index));
            }
            None => {
                sets.pop();
                sets.insert(0, None);
            }
            _ => {}
        }
        let Some(preset) = patmos_backdrop::presets().first() else {
            return Vec::new();
        };
        sets.into_iter()
            .map(|index| {
                let palette = index.and_then(|at| patmos_backdrop::PALETTES.get(at));
                let mut recipe = preset.recipe();
                recipe.colors = draft.colors.clone();
                if let Some(palette) = palette {
                    recipe = recipe.with_palette(palette.colors);
                }
                recipe.overlays.clear();
                recipe.set_movement(0, draft.scene);
                view::FundoColours {
                    index,
                    name: match palette {
                        Some(palette) => (if en { palette.en } else { palette.pt }).to_owned(),
                        None => self.tr.t("fundo-custom-colours"),
                    },
                    on: index == mine,
                    picture: match self.backdrop.style_picture(&recipe) {
                        Some(texture) => view::FundoPicture::Still(texture),
                        None => view::fundo_stand(&recipe),
                    },
                }
            })
            .collect()
    }

    /// Twelve ready looks taken evenly from the list, for the editor's first screen.
    fn featured_looks(&mut self) -> Vec<view::FundoFeatured> {
        const COUNT: usize = 12;
        let presets = patmos_backdrop::presets();
        let en = self.tr.lang() == "en";
        let step = (presets.len() / COUNT).max(1);
        presets
            .iter()
            .enumerate()
            .step_by(step)
            .take(COUNT)
            .map(|(index, preset)| {
                let recipe = preset.recipe();
                let (pt_name, en_name) = modelo_names(preset, &self.tr, &self.tr);
                view::FundoFeatured {
                    index,
                    name: if en { en_name } else { pt_name },
                    picture: match self.backdrop.stills.get(&recipe) {
                        Some(texture) => view::FundoPicture::Still(texture),
                        None => view::fundo_stand(&recipe),
                    },
                }
            })
            .collect()
    }

    /// Modelos…: the ready looks that match the search, with a still or a colour stand-in.
    fn modelos_page(&mut self) -> Option<view::FundoModelos> {
        if !self.backdrop.modelos_open() {
            return None;
        }
        self.backdrop.ask_modelo_stills();
        let en = self.tr.lang() == "en";
        let query = self.backdrop.modelos_search().to_owned();
        let pt = Tr::new("pt-BR");
        let english = Tr::new("en");
        let mut looks = Vec::new();
        for (index, preset) in patmos_backdrop::presets().iter().enumerate() {
            let recipe = preset.recipe();
            let (pt_name, en_name) = modelo_names(preset, &pt, &english);
            let colours = super::fundo_search::colours_of_recipe(&recipe.colors);
            let names = [
                &pt_name,
                &en_name,
                &scene_name(&pt, preset.scene),
                &scene_name(&english, preset.scene),
            ];
            if !super::fundo_search::look_matches(names.map(String::as_str), &colours, &query) {
                continue;
            }
            let picture = match self.backdrop.modelo_picture(&recipe) {
                Some(texture) => view::FundoPicture::Still(texture),
                None => view::FundoPicture::Stand {
                    field: view::fundo_color(&recipe.colors[0]),
                    light: view::fundo_color(&recipe.colors[1]),
                },
            };
            looks.push(view::FundoModelo {
                index,
                name: if en { en_name } else { pt_name },
                picture,
            });
        }
        Some(view::FundoModelos {
            looks,
            search: query,
            keep_colours: self.backdrop.keep_colours(),
        })
    }

    /// The draft's name as it would be stored if nobody typed one: the selected look's, or
    /// "<nome> · <cor>" once a colour differs from it. Empty for a new background.
    fn backdrop_default_name(&self) -> String {
        let Some(stored) = self.backdrop.selected_name() else {
            return String::new();
        };
        // Another movement is another look: the suggestion must not keep the old movement's name.
        let base = match self.backdrop.selected_scene() {
            Some(scene) if scene != self.backdrop.draft().scene => {
                scene_name(&self.tr, self.backdrop.draft().scene)
            }
            _ => display_name(&self.tr, stored),
        };
        if self.backdrop.changed() {
            let word = self.backdrop.light_word(self.tr.lang() == "en");
            format!("{base} · {word}")
        } else {
            base
        }
    }

    /// The name the page shows: typed, else the default, else "Novo fundo".
    pub(in crate::app) fn backdrop_shown_name(&self) -> String {
        if let Some(typed) = self.backdrop.typed_name() {
            return typed.to_owned();
        }
        let name = self.backdrop_default_name();
        if name.is_empty() {
            self.tr.t("fundo-new-name")
        } else {
            name
        }
    }

    /// The name to store: the key while the selected look is unchanged and nothing was typed,
    /// so a stock look keeps translating.
    fn backdrop_stored_name(&self) -> String {
        if let Some(typed) = self.backdrop.typed_name() {
            return typed.trim().to_owned();
        }
        match self.backdrop.selected_name() {
            Some(stored) if !self.backdrop.changed() => stored.to_owned(),
            _ => self.backdrop_default_name(),
        }
    }

    pub(in crate::app) fn store_backdrop(&mut self) {
        if let Err(err) = self.backdrop.store(&mut super::lock_library(&self.library)) {
            self.notice.problem(super::library_notice(&self.tr, &err));
        }
    }
}

pub(in crate::app) fn display_name(tr: &Tr, stored: &str) -> String {
    if let Some(id) = stored.strip_prefix("look:") {
        return tr.t(&format!("plugins-look-{id}"));
    }
    if let Some(number) = stored.strip_prefix("recipe:") {
        return tr.t_args("plugins-recipe", &[("n", number.to_owned())]);
    }
    stored.to_owned()
}

/// (pt-BR, en): movement · colour scheme, as proposed in ticket 04. A look whose colours
/// are not a scheme shows its own name, without the movement.
fn modelo_names(preset: &patmos_backdrop::Preset, pt: &Tr, en: &Tr) -> (String, String) {
    let palette = patmos_backdrop::PALETTES
        .iter()
        .find(|palette| palette.colors == preset.colors);
    match palette {
        Some(palette) => (
            format!("{} · {}", scene_name(pt, preset.scene), palette.pt),
            format!("{} · {}", scene_name(en, preset.scene), palette.en),
        ),
        None => (preset.pt.to_owned(), preset.name.to_owned()),
    }
}

fn scene_name(tr: &Tr, index: u32) -> String {
    let key = format!("plugins-scene-{index}");
    let text = tr.t(&key);
    if text == key {
        patmos_backdrop::SCENES
            .get(index as usize)
            .copied()
            .unwrap_or("")
            .to_owned()
    } else {
        text
    }
}

fn family_key(family: patmos_backdrop::Family) -> &'static str {
    use patmos_backdrop::Family;
    match family {
        Family::Navy => "plugins-family-navy",
        Family::Blue => "plugins-family-blue",
        Family::Gold => "plugins-family-gold",
        Family::Green => "plugins-family-green",
        Family::Violet => "plugins-family-violet",
        Family::Neutral => "plugins-family-neutral",
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui;
    use patmos_library::Library;

    use super::super::tests::app_on;
    use super::super::{PatmosApp, lock_library, view};

    fn app() -> PatmosApp {
        let (app, _) = app_on(Library::open_in_memory().expect("library"));
        app
    }

    fn setting(app: &PatmosApp, key: &str) -> Option<String> {
        lock_library(&app.library).setting(key).expect("setting")
    }

    #[test]
    fn a_page_exists_for_each_settings_topic_and_not_for_the_placeholders() {
        let ctx = egui::Context::default();
        let mut app = app();
        assert!(app.settings_page(&ctx).is_none(), "nothing open");
        let kinds = [
            (view::Topic::Phone, "phone"),
            (view::Topic::Obs, "obs"),
            (view::Topic::Sound, "sound"),
            (view::Topic::Output, "output"),
            (view::Topic::Language, "language"),
            (view::Topic::Updates, "updates"),
            (view::Topic::Backup, "backup"),
            (view::Topic::Plugins, "plugins"),
            (view::Topic::Emet, "emet"),
        ];
        for (topic, name) in kinds {
            app.floating.open_topic(topic);
            let page = app.settings_page(&ctx);
            let got = match page {
                Some(view::SettingsPage::Phone(_)) => "phone",
                Some(view::SettingsPage::Obs(_)) => "obs",
                Some(view::SettingsPage::Sound(_)) => "sound",
                Some(view::SettingsPage::Output(_)) => "output",
                Some(view::SettingsPage::Language(_)) => "language",
                Some(view::SettingsPage::Updates(_)) => "updates",
                Some(view::SettingsPage::Backup(_)) => "backup",
                Some(view::SettingsPage::Plugins(_)) => "plugins",
                Some(view::SettingsPage::Emet(_)) => "emet",
                #[cfg(feature = "design")]
                Some(view::SettingsPage::Draft(_)) => "draft",
                None => "none",
            };
            assert_eq!(got, name);
        }
        app.floating.open_topic(view::Topic::Songs);
        assert!(app.settings_page(&ctx).is_none(), "songs");
        app.floating.open_topic(view::Topic::Settings);
        assert!(
            matches!(app.settings_page(&ctx), Some(view::SettingsPage::Output(_))),
            "Configurações opens on Telas"
        );
    }

    #[test]
    fn a_list_row_opens_its_topic_and_the_chosen_row_follows() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Output);
        assert_eq!(app.settings_nav().chosen, view::SettingsRow::Output);
        app.apply_settings(&ctx, vec![Intent::Open(view::Topic::Sound)]);
        assert_eq!(app.floating.topic(), Some(view::Topic::Sound));
        assert_eq!(app.settings_nav().chosen, view::SettingsRow::Sound);
        assert!(matches!(
            app.settings_page(&ctx),
            Some(view::SettingsPage::Sound(_))
        ));
        let marks = app.settings_marks();
        assert_eq!(marks.alert, app.settings_nav().alert());
    }

    #[test]
    fn a_tile_goes_live_and_a_new_light_is_used_as_a_named_variation() {
        use crate::backdrop::Slot;
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Plugins);
        let page = |app: &mut PatmosApp| {
            let Some(view::SettingsPage::Plugins(page)) = app.settings_page(&ctx) else {
                panic!("plugins");
            };
            page
        };
        let first = page(&mut app);
        assert_eq!(first.filters.len(), 2 + patmos_backdrop::Family::ALL.len());
        let rays = first
            .tiles
            .iter()
            .find(|tile| tile.name == "Raios de luz")
            .expect("rays")
            .id;
        app.apply_settings(&ctx, vec![Intent::BackdropTile(rays)]);
        assert!(app.backdrop.on);
        assert_eq!(setting(&app, "backdrop_on").as_deref(), Some("1"));
        let live = page(&mut app);
        assert_eq!(live.live_name.as_deref(), Some("Raios de luz"));
        assert!(live.quick.live_unchanged);
        app.apply_settings(&ctx, vec![Intent::BackdropSwatch(Slot::Light, 3)]);
        let changed = page(&mut app);
        assert_eq!(changed.quick.title, "Raios de luz · roxo");
        assert!(changed.quick.changed);
        assert_eq!(
            changed.live_name.as_deref(),
            Some("Raios de luz"),
            "the preview is not on the projector yet"
        );
        app.apply_settings(&ctx, vec![Intent::BackdropUse]);
        let used = page(&mut app);
        assert_eq!(used.live_name.as_deref(), Some("Raios de luz · roxo"));
        assert!(used.tiles.iter().any(|tile| tile.name == "Raios de luz"));
        let book = setting(&app, "backdrop_book").expect("book");
        assert!(book.contains("Raios de luz · roxo"), "{book}");
    }

    #[test]
    fn a_suggested_name_follows_the_movement() {
        let ctx = egui::Context::default();
        let mut app = app();
        let first = app.backdrop.all_tiles().first().expect("a seeded look").id;
        app.apply_settings(&ctx, vec![view::SettingsIntent::BackdropTile(first)]);
        let before = app.backdrop_default_name();
        let other = (app.backdrop.draft().scene as usize + 1) % patmos_backdrop::SCENES.len();
        app.backdrop.set_movement(0, other);
        let after = app.backdrop_default_name();
        let scene = super::scene_name(&app.tr, app.backdrop.draft().scene);
        assert!(after.starts_with(&scene), "{before} -> {after}, {scene}");
    }

    #[test]
    fn the_editor_names_a_look_saves_it_and_fundos_goes_back() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Plugins);
        app.apply_settings(&ctx, vec![Intent::BackdropNew]);
        let Some(view::SettingsPage::Plugins(page)) = app.settings_page(&ctx) else {
            panic!("plugins");
        };
        let editor = page.editor.expect("the editor");
        assert_eq!(editor.name, "Novo fundo");
        let live = app.backdrop.live_name();
        app.apply_settings(
            &ctx,
            vec![
                Intent::BackdropName("Noite".to_owned()),
                Intent::BackdropSaveNew,
                Intent::BackdropBack,
            ],
        );
        assert_eq!(
            app.backdrop.live_name(),
            live,
            "Salvar como novo leaves the projector"
        );
        let Some(view::SettingsPage::Plugins(page)) = app.settings_page(&ctx) else {
            panic!("plugins");
        };
        assert!(page.editor.is_none());
        assert!(
            page.tiles
                .iter()
                .any(|tile| tile.name == "Noite" && tile.selected)
        );
    }

    #[test]
    fn a_look_without_a_scheme_shows_its_own_name_and_search_still_finds_it() {
        use super::super::fundo_search::look_matches;
        let (pt, en) = (super::Tr::new("pt-BR"), super::Tr::new("en"));
        let preset = patmos_backdrop::presets()
            .iter()
            .find(|preset| preset.name == "Deep Blue Aurora")
            .expect("preset");
        let (pt_name, en_name) = super::modelo_names(preset, &pt, &en);
        assert_eq!(pt_name, "Aurora azul profunda");
        assert_eq!(en_name, "Deep Blue Aurora");
        let mesh = patmos_backdrop::presets()
            .iter()
            .find(|preset| preset.name == "Envio · Navy Mesh")
            .expect("preset");
        let (pt_name, en_name) = super::modelo_names(mesh, &pt, &en);
        assert_eq!(pt_name, "Envio · Malha marinho");
        let (movement_pt, movement_en) = (
            super::scene_name(&pt, mesh.scene),
            super::scene_name(&en, mesh.scene),
        );
        let names = [&pt_name, &en_name, &movement_pt, &movement_en].map(String::as_str);
        for query in ["malha marinho", "navy mesh", &movement_pt, &movement_en] {
            assert!(look_matches(names, &[], query), "{query}");
        }
    }

    #[test]
    fn every_scene_has_a_pt_br_name() {
        let tr = crate::i18n::Tr::new("pt-BR");
        let mut missing = Vec::new();
        for index in 0..patmos_backdrop::SCENES.len() {
            let key = format!("plugins-scene-{index}");
            let name = tr.t(&key);
            if name == key || name.is_empty() {
                missing.push(key);
            }
        }
        assert!(
            missing.is_empty(),
            "scenes without a pt-BR name: {missing:?}"
        );
    }

    #[test]
    fn the_obs_mark_warns_while_it_is_on_and_not_connected() {
        let mut app = app();
        assert!(!app.settings_marks().obs_warning, "OBS is off");
        app.obs_settings.enabled = true;
        assert!(app.settings_marks().obs_warning, "on, and nothing answered");
        assert_eq!(app.settings_marks().phone, None, "the remote is off");
    }

    #[test]
    fn obs_fields_are_drafts_until_a_commit_and_the_port_keeps_five_characters() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Obs);
        app.apply_settings(
            &ctx,
            vec![
                Intent::ObsHost("10.0.0.9".to_owned()),
                Intent::ObsPort("445599999".to_owned()),
                Intent::ObsPassword("segredo".to_owned()),
                Intent::ObsMediaInput("Minha fonte".to_owned()),
            ],
        );
        assert_eq!(app.obs_port_text, "44559");
        assert_eq!(
            setting(&app, "obs_host"),
            None,
            "typing does not save, so OBS does not reconnect on every key"
        );
        app.apply_settings(&ctx, vec![Intent::ObsCommit]);
        assert_eq!(setting(&app, "obs_host").as_deref(), Some("10.0.0.9"));
        assert_eq!(setting(&app, "obs_port").as_deref(), Some("44559"));
        assert_eq!(setting(&app, "obs_password").as_deref(), Some("segredo"));
        assert_eq!(
            setting(&app, "obs_media_input").as_deref(),
            Some("Minha fonte")
        );
        // A scene pick saves with its commit.
        app.apply_settings(
            &ctx,
            vec![
                Intent::ObsSceneDuring("Cena A".to_owned()),
                Intent::ObsCommit,
            ],
        );
        assert_eq!(setting(&app, "obs_scene_during").as_deref(), Some("Cena A"));
    }

    #[test]
    fn a_draft_left_in_the_obs_page_is_saved_when_the_page_closes() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Obs);
        app.apply_settings(&ctx, vec![Intent::ObsHost("10.0.0.4".to_owned())]);
        assert_eq!(setting(&app, "obs_host"), None);
        app.floating.close_topic();
        app.apply_settings(&ctx, Vec::new());
        assert_eq!(setting(&app, "obs_host").as_deref(), Some("10.0.0.4"));
    }

    #[test]
    fn the_sound_page_changes_device_volume_and_mute_and_they_come_back() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.apply_settings(
            &ctx,
            vec![
                Intent::SoundDevice(Some("pulse/hdmi".to_owned())),
                Intent::SoundVolume(0.4),
                Intent::SoundMute(true),
            ],
        );
        assert_eq!(app.sound.device(), Some("pulse/hdmi"));
        assert_eq!(app.sound.volume_percent(), 40);
        assert!(app.sound.is_muted());
        app.flush_sound();
        let reloaded = super::super::sound::SoundSettings::load(&lock_library(&app.library));
        assert_eq!(reloaded.device(), Some("pulse/hdmi"));
        assert_eq!(reloaded.volume_percent(), 40);
        assert!(reloaded.is_muted());

        // The page lists the saved device even when it is not plugged in.
        app.floating.open_topic(view::Topic::Sound);
        let Some(view::SettingsPage::Sound(page)) = app.settings_page(&ctx) else {
            panic!("a sound page");
        };
        assert_eq!(
            page.devices[0].name, None,
            "the first choice is the default"
        );
        assert_eq!(
            page.selected.map(|index| page.devices[index].name.clone()),
            Some(Some("pulse/hdmi".to_owned()))
        );
        assert_eq!(page.percent, 40);
        assert!(page.muted);
    }

    #[test]
    fn saved_output_monitor_is_a_stored_index_or_nothing() {
        let mut library = Library::open_in_memory().expect("library");
        assert_eq!(super::saved_output_monitor(&library), None);
        library.set_setting("output_monitor", "2").expect("setting");
        assert_eq!(super::saved_output_monitor(&library), Some(2));
        library
            .set_setting("output_monitor", "abc")
            .expect("setting");
        assert_eq!(super::saved_output_monitor(&library), None);
    }

    #[test]
    fn saved_output_screen_reads_the_stored_screen_or_nothing() {
        let mut library = Library::open_in_memory().expect("library");
        assert_eq!(super::saved_output_screen(&library), None);
        library
            .set_setting(
                "output_monitor_screen",
                "\\\\.\\DISPLAY2\tEpson PJ\t1920\t1080",
            )
            .expect("setting");
        let screen = super::saved_output_screen(&library).expect("a screen");
        assert_eq!(screen.device, r"\\.\DISPLAY2");
        assert_eq!(screen.name, "Epson PJ");
        assert_eq!((screen.width, screen.height), (1920, 1080));
        library
            .set_setting("output_monitor_screen", "2")
            .expect("setting");
        assert_eq!(super::saved_output_screen(&library), None);
    }

    #[test]
    fn the_output_page_is_unavailable_with_windowed_and_moves_the_output_otherwise() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        assert!(app.windowed, "the test app is windowed");
        app.floating.open_topic(view::Topic::Output);
        let Some(view::SettingsPage::Output(page)) = app.settings_page(&ctx) else {
            panic!("an output page");
        };
        assert!(page.windowed);
        app.apply_settings(&ctx, vec![Intent::OutputMonitor(2)]);
        assert_eq!(
            super::with_shared(&app.shared, |shared| shared.monitor),
            0,
            "SetMonitor would make a windowed output fullscreen"
        );
        assert_eq!(
            setting(&app, "output_monitor"),
            None,
            "a windowed choice is not stored"
        );
        app.windowed = false;
        let Some(view::SettingsPage::Output(page)) = app.settings_page(&ctx) else {
            panic!("an output page");
        };
        assert!(!page.windowed);
        app.apply_settings(&ctx, vec![Intent::OutputMonitor(2)]);
        assert_eq!(super::with_shared(&app.shared, |shared| shared.monitor), 2);
        assert_eq!(setting(&app, "output_monitor").as_deref(), Some("2"));
    }

    #[test]
    fn the_lyric_fade_is_saved_while_the_output_is_windowed() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        assert!(app.windowed);
        assert_eq!(app.ui.state.lyric_fade_ms, 100);
        app.apply_settings(&ctx, vec![Intent::LyricFade("250".to_owned())]);
        assert_eq!(app.ui.state.lyric_fade_ms, 250);
        assert_eq!(
            super::with_shared(&app.shared, |shared| shared.lyric_fade_ms),
            250
        );
        app.persist_ui();
        app.flush_writes();
        assert_eq!(setting(&app, "ui_lyric_fade_ms").as_deref(), Some("250"));
        app.apply_settings(&ctx, vec![Intent::LyricFade("nope".to_owned())]);
        assert_eq!(app.ui.state.lyric_fade_ms, 250);
        app.apply_settings(&ctx, vec![Intent::LyricFade("0".to_owned())]);
        assert_eq!(app.ui.state.lyric_fade_ms, 0);
        app.apply_settings(&ctx, vec![Intent::LyricFadeMs(180)]);
        assert_eq!(app.ui.state.lyric_fade_ms, 180);
    }

    #[test]
    fn turning_the_smooth_change_off_cuts_and_keeps_the_milliseconds() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        let leg = |app: &super::PatmosApp| super::with_shared(&app.shared, |s| s.lyric_fade_ms);
        app.apply_settings(&ctx, vec![Intent::LyricFadeMs(180)]);
        app.apply_settings(&ctx, vec![Intent::LyricSmooth(false)]);
        assert_eq!(leg(&app), 0, "off cuts");
        assert_eq!(app.ui.state.lyric_fade_ms, 180, "the milliseconds are kept");
        app.apply_settings(&ctx, vec![Intent::LyricFadeMs(300)]);
        assert_eq!(leg(&app), 0, "still a cut while off");
        app.persist_ui();
        app.flush_writes();
        assert_eq!(setting(&app, "ui_lyric_smooth").as_deref(), Some("0"));
        app.apply_settings(&ctx, vec![Intent::LyricSmooth(true)]);
        assert_eq!(leg(&app), 300);
    }

    #[test]
    fn the_chosen_language_is_stored_for_the_next_start() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Language);
        app.apply_settings(&ctx, vec![Intent::Language(1)]);
        app.flush_writes();
        assert_eq!(setting(&app, "ui_lang").as_deref(), Some("en"));
        let Some(view::SettingsPage::Language(page)) = app.settings_page(&ctx) else {
            panic!("the language page is open");
        };
        assert_eq!(page.selected, 1);
        assert!(page.restart, "the screen is still in Portuguese");
    }

    #[test]
    fn a_running_update_check_leaves_the_row_quiet() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.apply_settings(&ctx, vec![Intent::UpdatesCheck]);
        let row = app.updates_row();
        assert_eq!(
            row.word, None,
            "only a row that needs a look says something"
        );
        assert_eq!(row.status, view::Status::Off);
    }

    #[test]
    fn the_test_pattern_follows_the_page_and_the_output_window() {
        use view::SettingsIntent as Intent;
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Output);
        app.apply_settings(&ctx, vec![Intent::OutputTest(true)]);
        assert!(super::with_shared(&app.shared, |shared| shared.test_pattern));
        app.settle_test_pattern(&ctx);
        assert!(super::with_shared(&app.shared, |shared| shared.test_pattern));
        app.floating.close_topic();
        app.settle_test_pattern(&ctx);
        assert!(!super::with_shared(&app.shared, |shared| shared.test_pattern));
        app.floating.open_topic(view::Topic::Output);
        app.apply_settings(&ctx, vec![Intent::OutputTest(true)]);
        app.projection_toggles = 1;
        app.settle_test_pattern(&ctx);
        assert!(
            !super::with_shared(&app.shared, |shared| shared.test_pattern),
            "no output window"
        );
    }

    #[test]
    fn the_updates_page_offers_the_log_only_when_there_is_one() {
        let ctx = egui::Context::default();
        let mut app = app();
        app.floating.open_topic(view::Topic::Updates);
        let Some(view::SettingsPage::Updates(page)) = app.settings_page(&ctx) else {
            panic!("the updates page");
        };
        assert!(!page.has_log);
        let mut app = app.with_log_path(Some("/data/patmos/patmos.log".into()));
        app.floating.open_topic(view::Topic::Updates);
        let Some(view::SettingsPage::Updates(page)) = app.settings_page(&ctx) else {
            panic!("the updates page");
        };
        assert!(page.has_log);
    }
}
