//! The song detail window: the song's versions as a grid of buttons and the lyrics
//! of the version being looked at, beside the library panel.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. Which version is marked to
//! add, what renaming or deleting does, and the song editor are the application's.

use super::purpose::{Purpose, PurposeExt};
use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Button, Metrics, TextInput, Width};

const DETAIL_COLUMNS: usize = 2;
const DETAIL_ADD_W: f32 = 112.0;

/// What the window shows.
pub(crate) struct State<'a> {
    /// The song's title: the window's title.
    pub title: &'a str,
    pub artist: &'a str,
    /// The version names, in order.
    pub versions: &'a [String],
    /// The version marked to add (blue), if one is.
    pub chosen: Option<usize>,
    /// The version whose lyrics show.
    pub looking: usize,
    pub lyrics: &'a str,
    /// The name being typed while renaming the version looked at.
    pub rename: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// A version button: looks at it and marks it (or unmarks it when it is the chosen one).
    Choose(usize),
    /// The small yellow "+ Versão": the song editor on a copy of the version looked at.
    AddVersion,
    /// "Editar": the song editor on the version looked at.
    Edit,
    StartRename,
    RenameText(String),
    RenameSave,
    RenameCancel,
    /// The red "Apagar": the confirmation asks first.
    Delete,
}

/// A control the window drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Version(usize),
    Add,
    Edit,
    Rename,
    Delete,
    RenameField,
    RenameSave,
    RenameCancel,
    Lyrics,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// Draws the window in `rect`, the body of the floating detail panel.
pub(super) fn body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let mut window = Window {
        ui,
        metrics,
        tr,
        state,
        out: &mut out,
        rect,
        y: rect.top(),
    };
    window.run();
    out
}

struct Window<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    state: &'a State<'a>,
    out: &'a mut Out,
    rect: Rect,
    y: f32,
}

impl Window<'_> {
    fn band(&mut self, h: f32) -> Rect {
        let rect = Rect::from_min_size(
            Pos2::new(self.rect.left(), self.y),
            Vec2::new(self.rect.width(), h),
        );
        self.y += h + self.metrics.px(patmos_kit::space::SM);
        rect
    }

    fn button(&mut self, control: Control, rect: Rect, button: Button<'_>) -> bool {
        let metrics = self.metrics;
        let mut child = patmos_kit::place(self.ui, rect, ("detail-button", control));
        let response = button.width(Width::Fill).show(&mut child, metrics, control);
        self.out.controls.push((control, rect));
        response.intent.is_some()
    }

    fn run(&mut self) {
        let state = self.state;
        let metrics = self.metrics;
        let h = metrics.px(patmos_kit::size::CONTROL);
        let many = state.versions.len() > 1;
        let caption = self.band(metrics.px(patmos_kit::size::HELP_H));
        patmos_kit::paint_text(
            self.ui,
            caption,
            &self.tr.t(if many {
                "detail-versions"
            } else {
                "detail-only-version"
            }),
            patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
            self.ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        self.grid();
        let add = self.band(h);
        let add = Rect::from_min_size(add.min, Vec2::new(metrics.px(DETAIL_ADD_W), h));
        let label = self.tr.t("version-add");
        if self.button(Control::Add, add, Button::new(&label).purpose(Purpose::Add)) {
            self.out.intents.push(Intent::AddVersion);
        }
        if many {
            self.manage(h);
        }
        self.lyrics();
    }

    /// The grid of version buttons; the chosen one is blue.
    fn grid(&mut self) {
        let state = self.state;
        if state.versions.is_empty() {
            return;
        }
        let metrics = self.metrics;
        let labels: Vec<&str> = state.versions.iter().map(String::as_str).collect();
        let columns = labels.len().min(DETAIL_COLUMNS);
        let rows = labels.len().div_ceil(columns);
        let gap = metrics.px(patmos_kit::space::XS);
        let button_h = metrics.px(patmos_kit::size::CONTROL);
        let area = self.band(rows as f32 * button_h + (rows - 1) as f32 * gap);
        let mut child = patmos_kit::place(self.ui, area, "detail-versions");
        let response = patmos_kit::choice_grid(
            &mut child,
            metrics,
            "detail-version-grid",
            patmos_kit::ChoiceGrid {
                labels: &labels,
                selected: state.chosen,
                columns,
                enabled: true,
                width: area.width() / metrics.scale,
            },
        );
        let button_w = (area.width() - gap * (columns - 1) as f32) / columns as f32;
        for index in 0..labels.len() {
            self.out.controls.push((
                Control::Version(index),
                Rect::from_min_size(
                    Pos2::new(
                        area.left() + (index % columns) as f32 * (button_w + gap),
                        area.top() + (index / columns) as f32 * (button_h + gap),
                    ),
                    Vec2::new(button_w, button_h),
                ),
            ));
        }
        if let Some(patmos_kit::ChoiceIntent::Choose(index)) = response.intent {
            self.out.intents.push(Intent::Choose(index));
        }
    }

    /// "Editar", "Renomear" and the red "Apagar" for the version looked at, or the rename row.
    fn manage(&mut self, h: f32) {
        let metrics = self.metrics;
        let gap = metrics.px(patmos_kit::space::XS);
        if let Some(name) = self.state.rename {
            let row = self.band(metrics.px(patmos_kit::size::CONTROL));
            let button_w = (row.width() - 2.0 * gap) / 4.0;
            let field = Rect::from_min_max(
                row.min,
                Pos2::new(row.right() - 2.0 * (button_w + gap), row.bottom()),
            );
            let mut text = name.to_owned();
            let hint = self.tr.t("version-rename-hint");
            let mut child = patmos_kit::place(self.ui, field, "detail-rename");
            let response = patmos_kit::edit_in(
                &mut child,
                metrics,
                field,
                TextInput {
                    text: &mut text,
                    hint: &hint,
                    enabled: true,
                    on: true,
                    width: field.width() / metrics.scale,
                    password: false,
                    number: false,
                    focus: false,
                    select_all: false,
                    invalid: false,
                },
            );
            self.out.controls.push((Control::RenameField, field));
            match response.intent {
                Some(patmos_kit::TextIntent::Changed) => {
                    self.out.intents.push(Intent::RenameText(text));
                }
                Some(patmos_kit::TextIntent::Committed)
                    if self.ui.input(|input| input.key_pressed(egui::Key::Enter)) =>
                {
                    self.out.intents.push(Intent::RenameSave);
                }
                _ => {}
            }
            let save = Rect::from_min_size(
                Pos2::new(field.right() + gap, row.top()),
                Vec2::new(button_w, row.height()),
            );
            let cancel = Rect::from_min_size(
                Pos2::new(save.right() + gap, row.top()),
                Vec2::new(button_w, row.height()),
            );
            let label = self.tr.t("save");
            if self.button(
                Control::RenameSave,
                save,
                Button::new(&label).purpose(Purpose::Save),
            ) {
                self.out.intents.push(Intent::RenameSave);
            }
            let label = self.tr.t("cancel");
            if self.button(Control::RenameCancel, cancel, Button::new(&label)) {
                self.out.intents.push(Intent::RenameCancel);
            }
            return;
        }
        let row = self.band(h);
        let width = (row.width() - 2.0 * gap) / 3.0;
        let entries = [
            (Control::Edit, "version-edit", Purpose::Plain, Intent::Edit),
            (
                Control::Rename,
                "version-rename",
                Purpose::Plain,
                Intent::StartRename,
            ),
            (
                Control::Delete,
                "version-delete",
                Purpose::Delete,
                Intent::Delete,
            ),
        ];
        for (slot, (control, key, tone, intent)) in entries.into_iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(row.left() + slot as f32 * (width + gap), row.top()),
                Vec2::new(width, h),
            );
            let label = self.tr.t(key);
            if self.button(control, rect, Button::new(&label).purpose(tone)) {
                self.out.intents.push(intent);
            }
        }
    }

    /// The artist and the lyrics of the version looked at, in a scroll area of their own.
    fn lyrics(&mut self) {
        let state = self.state;
        let metrics = self.metrics;
        let area = Rect::from_min_max(
            Pos2::new(self.rect.left(), self.y),
            Pos2::new(self.rect.right(), self.rect.bottom().max(self.y)),
        );
        if area.height() <= 0.0 {
            return;
        }
        self.out.controls.push((Control::Lyrics, area));
        let mut child = patmos_kit::place(self.ui, area, "detail-lyrics");
        child.set_clip_rect(area);
        let name = state.versions.get(state.looking).map_or("", String::as_str);
        patmos_kit::scroll_y(&mut child, "detail-lyrics-scroll", |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, metrics.px(patmos_kit::space::XS));
            let width = ui.available_width();
            let paragraph = |ui: &mut egui::Ui, text: &str, font: egui::FontId, color| {
                let galley = ui.painter().layout(text.to_owned(), font, color, width);
                let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                ui.painter().galley(rect.min, galley, color);
            };
            if !state.artist.is_empty() {
                paragraph(
                    ui,
                    state.artist,
                    patmos_kit::regular(metrics.px(patmos_kit::TextRole::Small.size())),
                    ui.theme().text.muted,
                );
            }
            if state.versions.len() > 1 && !name.is_empty() {
                paragraph(
                    ui,
                    name,
                    patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Body.size())),
                    ui.theme().text.primary,
                );
            }
            paragraph(
                ui,
                state.lyrics,
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                ui.theme().text.primary,
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);
    /// What the detail window gives its body at 1280x680: 320 x 480, a title row and padding.
    const BODY: Vec2 = Vec2::new(304.0, 428.0);

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        state: &State<'_>,
        events: Vec<egui::Event>,
    ) -> (Out, Rect) {
        let rect = Rect::from_min_size(Pos2::new(870.0, 140.0), BODY);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(body(ui, rect, Metrics::new(1.0), tr, state));
            },
        )
        .drop_without_applying_deltas();
        (out.expect("a frame"), rect)
    }

    fn names(count: usize) -> Vec<String> {
        ["Original", "Acústico", "Curto", "Longo"]
            .iter()
            .take(count)
            .map(|name| (*name).to_owned())
            .collect()
    }

    fn sample<'a>(versions: &'a [String], rename: Option<&'a str>) -> State<'a> {
        State {
            title: "Grande é o Senhor",
            artist: "Banda",
            versions,
            chosen: Some(0),
            looking: 0,
            lyrics: "Linha um\nLinha dois\n\nRefrão\nLinha três",
            rename,
        }
    }

    fn pointer(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let _ = render(&ctx, &tr, state, Vec::new());
        let (first, _) = render(&ctx, &tr, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let events = vec![
            egui::Event::PointerMoved(pos),
            pointer(pos, true),
            pointer(pos, false),
        ];
        render(&ctx, &tr, state, events).0.intents
    }

    #[test]
    fn the_controls_sit_inside_the_window_in_both_languages() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            for count in [1, 2, 4] {
                let versions = names(count);
                for rename in [None, Some("Novo")] {
                    let state = sample(&versions, rename);
                    let ctx = fresh();
                    let _ = render(&ctx, &tr, &state, Vec::new());
                    let (out, rect) = render(&ctx, &tr, &state, Vec::new());
                    for (control, placed) in &out.controls {
                        assert!(
                            rect.expand(0.5).contains_rect(*placed),
                            "{language} {count} {control:?} {placed:?}"
                        );
                    }
                    let drawn = |control| out.controls.iter().any(|(found, _)| *found == control);
                    assert!(drawn(Control::Add));
                    assert!(drawn(Control::Lyrics));
                    assert_eq!(drawn(Control::Delete), count > 1 && rename.is_none());
                    assert_eq!(drawn(Control::RenameField), count > 1 && rename.is_some());
                }
            }
        }
    }

    #[test]
    fn a_single_version_has_no_edit_rename_or_delete() {
        let versions = names(1);
        let state = sample(&versions, None);
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let _ = render(&ctx, &tr, &state, Vec::new());
        let (out, _) = render(&ctx, &tr, &state, Vec::new());
        for control in [Control::Edit, Control::Rename, Control::Delete] {
            assert!(
                !out.controls.iter().any(|(found, _)| *found == control),
                "{control:?} drawn for one version"
            );
        }
    }

    #[test]
    fn each_button_asks_for_its_intent() {
        let versions = names(3);
        let state = sample(&versions, None);
        assert_eq!(click(&state, Control::Version(2)), vec![Intent::Choose(2)]);
        assert_eq!(click(&state, Control::Add), vec![Intent::AddVersion]);
        assert_eq!(click(&state, Control::Edit), vec![Intent::Edit]);
        assert_eq!(click(&state, Control::Rename), vec![Intent::StartRename]);
        assert_eq!(click(&state, Control::Delete), vec![Intent::Delete]);
        let renaming = sample(&versions, Some("Novo"));
        assert_eq!(
            click(&renaming, Control::RenameSave),
            vec![Intent::RenameSave]
        );
        assert_eq!(
            click(&renaming, Control::RenameCancel),
            vec![Intent::RenameCancel]
        );
    }

    #[test]
    fn the_detail_window_does_not_scroll_at_1280_by_680_or_at_the_smallest_scale_in_both_languages()
    {
        use super::super::shell::{Slot, body_of};
        for size in [Vec2::new(1280.0, 680.0), Vec2::new(960.0, 510.0)] {
            let (rect, metrics) = body_of(size, Slot::Detail);
            for language in ["pt-BR", "en"] {
                let tr = Tr::new(language);
                for count in [1, 4] {
                    let versions = names(count);
                    for rename in [None, Some("Novo")] {
                        let state = sample(&versions, rename);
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
                                    let _ = body(ui, rect, metrics, &tr, &state);
                                },
                            )
                            .drop_without_applying_deltas();
                            over = patmos_kit::scroll_overflow(&ctx);
                        }
                        assert!(
                            over <= 0.5,
                            "{language} {size:?} {count}: overflows by {over}"
                        );
                    }
                }
            }
        }
    }
}
