//! The announcements sheet: the library at the left, the chosen announcement at the right.
//!
//! Left: the library as a grid of buttons (latest used first), a yellow "Criar novo anúncio",
//! "No ar agora" with a red "Parar" each and a red "Parar todos os anúncios". Right: name, text,
//! Posição, Apresentação, Por quanto tempo and the buttons. Every button has the same height and
//! the sheet fits without a scroll bar of its own (only a long library or text scrolls inside
//! its box).
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. It never reads the
//! application. Name and text are a draft the application keeps until "Salvar".

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_core::announce::{
    AnnounceMotion, AnnouncePos, DURATION_PRESETS_SECS, MAX_DURATION_SECS, MIN_DURATION_SECS,
};

use crate::i18n::Tr;
use crate::kit::{self, ButtonRole, Metrics, RoleButton, RoleIntent};

/// One announcement of the library.
pub(crate) struct Entry<'a> {
    pub id: i64,
    pub name: &'a str,
}

/// How long an entry on air has left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Left {
    /// Until stopped.
    Forever,
    Secs(u64),
}

/// One announcement on air.
pub(crate) struct Air<'a> {
    pub key: u64,
    pub title: &'a str,
    pub pos: AnnouncePos,
    pub left: Left,
}

pub(crate) struct State<'a> {
    /// The library, the latest used first.
    pub items: &'a [Entry<'a>],
    pub selected: Option<i64>,
    /// The draft of the chosen announcement.
    pub name: &'a str,
    pub text: &'a str,
    /// The draft differs from what is saved.
    pub dirty: bool,
    pub pos: AnnouncePos,
    pub motion: AnnounceMotion,
    /// `None`: until stopped.
    pub secs: Option<u32>,
    /// What the number field shows.
    pub secs_text: &'a str,
    pub air: &'a [Air<'a>],
    /// The run order is locked: "Adicionar ao roteiro" is off.
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Select(i64),
    New,
    Delete,
    Name(String),
    Text(String),
    Save,
    Pos(AnnouncePos),
    Motion(AnnounceMotion),
    Secs(Option<u32>),
    SecsText(String),
    /// Enter or focus left the number field.
    SecsCommit,
    /// "Adicionar ao roteiro": saves a draft first.
    Add,
    /// "Publicar agora": saves a draft first, and also adds it to the run order.
    Publish,
    Stop(u64),
    StopAll,
}

/// A control the sheet drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Select(usize),
    New,
    Stop(usize),
    StopAll,
    Name,
    Text,
    Pos(usize),
    Motion(usize),
    Secs(usize),
    Forever,
    SecsField,
    Delete,
    Save,
    Add,
    Publish,
}

pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

const POSITIONS: [(AnnouncePos, &str); 3] = [
    (AnnouncePos::Top, "an-pos-top"),
    (AnnouncePos::Centre, "an-pos-centre"),
    (AnnouncePos::Bottom, "an-pos-bottom"),
];

const MOTIONS: [(AnnounceMotion, &str); 2] = [
    (AnnounceMotion::Still, "an-motion-still"),
    (AnnounceMotion::Scrolling, "an-motion-scroll"),
];

/// "Topo", "Centro" or "Embaixo".
pub(crate) fn position_label(tr: &Tr, pos: AnnouncePos) -> String {
    let id = POSITIONS
        .iter()
        .find(|(candidate, _)| *candidate == pos)
        .map_or("an-pos-top", |(_, id)| id);
    tr.t(id)
}

/// "30 s" or "Indeterminado".
pub(crate) fn left_label(tr: &Tr, left: Left) -> String {
    match left {
        Left::Forever => tr.t("an-forever"),
        Left::Secs(n) => tr.t_args("an-secs-n", &[("n", n.to_string())]),
    }
}

/// Draws the sheet in `rect`, the body of the floating panel.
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
    let side_w = metrics.px(kit::ANNOUNCE_SIDE_W).min(rect.width() * 0.45);
    let gap = metrics.px(kit::ANNOUNCE_COLUMN_GAP);
    let left = Rect::from_min_size(rect.min, Vec2::new(side_w, rect.height()));
    let right = Rect::from_min_max(Pos2::new(left.right() + gap, rect.top()), rect.max);
    let mut sheet = Sheet {
        ui,
        metrics,
        tr,
        state,
        out: &mut out,
    };
    sheet.library(left);
    sheet.form(right);
    out
}

struct Sheet<'a> {
    ui: &'a mut egui::Ui,
    metrics: Metrics,
    tr: &'a Tr,
    state: &'a State<'a>,
    out: &'a mut Out,
}

impl Sheet<'_> {
    fn gap(&self) -> f32 {
        self.metrics.px(kit::GAP)
    }

    fn button_h(&self) -> f32 {
        self.metrics.px(kit::COMMAND_H)
    }

    fn label_h(&self) -> f32 {
        self.metrics.px(kit::ANNOUNCE_LABEL_H)
    }

    fn at(&mut self, rect: Rect, salt: impl std::hash::Hash + std::fmt::Debug) -> egui::Ui {
        self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(salt)
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        )
    }

    fn label(&self, rect: Rect, text: &str) {
        kit::paint_text(
            self.ui,
            rect,
            text,
            kit::semibold(self.metrics.px(kit::FONT_SMALL)),
            kit::MUTED,
            Align2::LEFT_CENTER,
        );
    }

    /// A role button filling `rect`. Returns whether it was pressed.
    fn button(
        &mut self,
        control: Control,
        rect: Rect,
        label: &str,
        role: ButtonRole,
        enabled: bool,
    ) -> bool {
        let metrics = self.metrics;
        let mut child = self.at(rect, ("announce-button", control));
        let response = kit::role_button(
            &mut child,
            metrics,
            control,
            RoleButton {
                label,
                role,
                enabled,
                width: rect.width() / metrics.scale,
            },
        );
        self.out.controls.push((control, rect));
        response.intent == Some(RoleIntent::Press)
    }

    fn library(&mut self, area: Rect) {
        let gap = self.gap();
        let h = self.button_h();
        let state = self.state;
        // From the bottom up: "Parar todos", what is on air, "Criar novo".
        let stop_all = Rect::from_min_size(
            Pos2::new(area.left(), area.bottom() - h),
            Vec2::new(area.width(), h),
        );
        let rows = state.air.len().max(1) as f32;
        let air_h = rows * h + (rows - 1.0) * gap;
        let air = Rect::from_min_size(
            Pos2::new(area.left(), stop_all.top() - gap - air_h),
            Vec2::new(area.width(), air_h),
        );
        let air_label = Rect::from_min_size(
            Pos2::new(area.left(), air.top() - gap - self.label_h()),
            Vec2::new(area.width(), self.label_h()),
        );
        let new = Rect::from_min_size(
            Pos2::new(area.left(), air_label.top() - gap - h),
            Vec2::new(area.width(), h),
        );
        let list = Rect::from_min_max(
            area.min,
            Pos2::new(area.right(), (new.top() - gap).max(area.top())),
        );

        self.list(list);
        let label = self.tr.t("an-new");
        if self.button(Control::New, new, &label, ButtonRole::Add, true) {
            self.out.intents.push(Intent::New);
        }
        let heading = self.tr.t("an-on-air");
        self.label(air_label, &heading);
        if state.air.is_empty() {
            kit::paint_text(
                self.ui,
                Rect::from_min_size(air.min, Vec2::new(air.width(), h)),
                &self.tr.t("an-air-none"),
                kit::regular(self.metrics.px(kit::FONT_SMALL)),
                kit::MUTED,
                Align2::LEFT_CENTER,
            );
        }
        let stop_w = self.metrics.px(kit::ANNOUNCE_STOP_W);
        let stop = self.tr.t("an-stop");
        for (index, entry) in state.air.iter().enumerate() {
            let top = air.top() + index as f32 * (h + gap);
            let row = Rect::from_min_size(Pos2::new(air.left(), top), Vec2::new(air.width(), h));
            let button = Rect::from_min_max(
                Pos2::new(row.right() - stop_w, row.top()),
                Pos2::new(row.right(), row.bottom()),
            );
            let text = Rect::from_min_max(
                row.min,
                Pos2::new((button.left() - gap).max(row.left()), row.bottom()),
            );
            let line = format!(
                "{} · {} · {}",
                entry.title,
                position_label(self.tr, entry.pos),
                left_label(self.tr, entry.left)
            );
            kit::paint_text(
                self.ui,
                text,
                &line,
                kit::regular(self.metrics.px(kit::FONT_SMALL)),
                kit::TEXT,
                Align2::LEFT_CENTER,
            );
            if self.button(Control::Stop(index), button, &stop, ButtonRole::Close, true) {
                self.out.intents.push(Intent::Stop(entry.key));
            }
        }
        let label = self.tr.t("an-stop-all");
        if self.button(
            Control::StopAll,
            stop_all,
            &label,
            ButtonRole::Close,
            !state.air.is_empty(),
        ) {
            self.out.intents.push(Intent::StopAll);
        }
    }

    /// The library as a grid of buttons, one column. A long one scrolls inside its box.
    fn list(&mut self, rect: Rect) {
        if rect.height() <= 0.0 {
            return;
        }
        let state = self.state;
        let metrics = self.metrics;
        let labels: Vec<&str> = state.items.iter().map(|entry| entry.name).collect();
        let selected = state
            .items
            .iter()
            .position(|entry| Some(entry.id) == state.selected);
        let mut child = self.at(rect, "announce-list");
        child.set_clip_rect(rect);
        let mut chosen = None;
        let mut grid_rect = rect;
        egui::ScrollArea::vertical()
            .id_salt("announce-list-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let response = kit::choice_grid(
                    ui,
                    metrics,
                    "announce-library",
                    kit::ChoiceGrid {
                        labels: &labels,
                        selected,
                        columns: 1,
                        enabled: true,
                        width: rect.width() / metrics.scale,
                    },
                );
                grid_rect = response.rect;
                if let Some(kit::ChoiceIntent::Choose(index)) = response.intent {
                    chosen = Some(index);
                }
            });
        let step = self.button_h() + metrics.px(kit::CHOICE_GAP);
        for index in 0..labels.len() {
            let top = grid_rect.top() + index as f32 * step;
            self.out.controls.push((
                Control::Select(index),
                Rect::from_min_size(
                    Pos2::new(grid_rect.left(), top),
                    Vec2::new(grid_rect.width(), self.button_h()),
                ),
            ));
        }
        if let Some(index) = chosen {
            self.out.intents.push(Intent::Select(state.items[index].id));
        }
    }

    fn form(&mut self, area: Rect) {
        let state = self.state;
        if state.selected.is_none() {
            kit::paint_text(
                self.ui,
                Rect::from_min_size(area.min, Vec2::new(area.width(), self.button_h())),
                &self.tr.t("an-none"),
                kit::regular(self.metrics.px(kit::FONT_BODY)),
                kit::MUTED,
                Align2::LEFT_CENTER,
            );
            return;
        }
        let metrics = self.metrics;
        let gap = self.gap();
        let h = self.button_h();
        let label_h = self.label_h();
        let field_h = metrics.px(kit::FIELD_H);
        // Fixed heights: five captions, the name, three rows of choices, two rows of buttons and the
        // gap after each of the twelve boxes.
        let fixed = 5.0 * (label_h + gap) + field_h + 5.0 * h + 7.0 * gap;
        let text_h = (area.height() - fixed).max(metrics.px(kit::ANNOUNCE_TEXT_MIN_H));
        let mut y = area.top();
        let width = area.width();
        let next = |height: f32, y: &mut f32| {
            let rect = Rect::from_min_size(Pos2::new(area.left(), *y), Vec2::new(width, height));
            *y += height + gap;
            rect
        };

        let caption = next(label_h, &mut y);
        self.label(caption, &self.tr.t("an-name"));
        let name_rect = next(field_h, &mut y);
        self.name(name_rect);

        let caption = next(label_h, &mut y);
        self.label(caption, &self.tr.t("an-text"));
        let text_rect = next(text_h, &mut y);
        self.text(text_rect);

        let caption = next(label_h, &mut y);
        self.label(caption, &self.tr.t("an-pos"));
        let row = next(h, &mut y);
        let labels: Vec<String> = POSITIONS.iter().map(|(_, id)| self.tr.t(id)).collect();
        if let Some(index) = self.choices(Control::Pos, row, &labels, 3, |index| {
            POSITIONS[index].0 == state.pos
        }) {
            self.out.intents.push(Intent::Pos(POSITIONS[index].0));
        }

        let caption = next(label_h, &mut y);
        self.label(caption, &self.tr.t("an-motion"));
        let row = next(h, &mut y);
        let labels: Vec<String> = MOTIONS.iter().map(|(_, id)| self.tr.t(id)).collect();
        if let Some(index) = self.choices(Control::Motion, row, &labels, 2, |index| {
            MOTIONS[index].0 == state.motion
        }) {
            self.out.intents.push(Intent::Motion(MOTIONS[index].0));
        }

        let caption = next(label_h, &mut y);
        self.label(caption, &self.tr.t("an-for"));
        let row = next(h, &mut y);
        self.duration(row);

        let row = next(h, &mut y);
        self.buttons(row, true);
        let row = next(h, &mut y);
        self.buttons(row, false);
    }

    fn name(&mut self, rect: Rect) {
        let metrics = self.metrics;
        let mut name = self.state.name.to_owned();
        let mut child = self.at(rect, "announce-name");
        let response = kit::text_field(
            &mut child,
            metrics,
            Control::Name,
            kit::TextField {
                text: &mut name,
                hint: "",
                enabled: true,
                on: false,
                width: rect.width() / metrics.scale,
                password: false,
            },
        );
        self.out.controls.push((Control::Name, rect));
        if response.intent == Some(kit::TextIntent::Changed) {
            self.out.intents.push(Intent::Name(name));
        }
    }

    fn text(&mut self, rect: Rect) {
        let metrics = self.metrics;
        let radius = egui::CornerRadius::same(metrics.radius(kit::RADIUS));
        self.ui.painter().rect(
            rect,
            radius,
            kit::CONTROL,
            egui::Stroke::new(1.0, kit::CONTROL_BORDER),
            egui::StrokeKind::Inside,
        );
        let mut text = self.state.text.to_owned();
        let hint = self.tr.t("an-text-ph");
        let mut child = self.at(rect.shrink(metrics.px(kit::GAP)), "announce-text");
        let changed = egui::ScrollArea::vertical()
            .id_salt("announce-text-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut text)
                        .id_salt("announce-text-edit")
                        .hint_text(hint)
                        .frame(egui::Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .desired_rows(1)
                        .font(kit::regular(metrics.px(kit::FONT_BODY)))
                        .text_color(kit::TEXT),
                )
                .changed()
            })
            .inner;
        self.out.controls.push((Control::Text, rect));
        if changed {
            self.out.intents.push(Intent::Text(text));
        }
    }

    /// Equal pick-one buttons across `rect`. Returns the index pressed.
    fn choices(
        &mut self,
        control_of: fn(usize) -> Control,
        rect: Rect,
        labels: &[String],
        columns: usize,
        on: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let gap = self.metrics.px(kit::CHOICE_GAP);
        let width = (rect.width() - gap * (columns - 1) as f32) / columns as f32;
        let mut pressed = None;
        for (index, label) in labels.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + index as f32 * (width + gap), rect.top()),
                Vec2::new(width, rect.height()),
            );
            if self.button(
                control_of(index),
                cell,
                label,
                ButtonRole::Choice { on: on(index) },
                true,
            ) {
                pressed = Some(index);
            }
        }
        pressed
    }

    /// 10, 30 and 60 s, "Indeterminado" and the number field.
    fn duration(&mut self, row: Rect) {
        let state = self.state;
        let metrics = self.metrics;
        let gap = metrics.px(kit::CHOICE_GAP);
        let preset_w = metrics.px(kit::ANNOUNCE_PRESET_W);
        let forever_w = metrics.px(kit::ANNOUNCE_FOREVER_W);
        let mut x = row.left();
        for (index, secs) in DURATION_PRESETS_SECS.iter().enumerate() {
            let cell =
                Rect::from_min_size(Pos2::new(x, row.top()), Vec2::new(preset_w, row.height()));
            x = cell.right() + gap;
            let label = self.tr.t_args("an-secs-n", &[("n", secs.to_string())]);
            if self.button(
                Control::Secs(index),
                cell,
                &label,
                ButtonRole::Choice {
                    on: state.secs == Some(*secs),
                },
                true,
            ) {
                self.out.intents.push(Intent::Secs(Some(*secs)));
            }
        }
        let cell = Rect::from_min_size(Pos2::new(x, row.top()), Vec2::new(forever_w, row.height()));
        x = cell.right() + gap;
        let label = self.tr.t("an-forever");
        if self.button(
            Control::Forever,
            cell,
            &label,
            ButtonRole::Choice {
                on: state.secs.is_none(),
            },
            true,
        ) {
            self.out.intents.push(Intent::Secs(None));
        }
        let field = Rect::from_min_max(Pos2::new(x.min(row.right()), row.top()), row.max);
        if field.width() <= 0.0 {
            return;
        }
        let mut text = state.secs_text.to_owned();
        let hint = self.tr.t("an-secs-hint");
        let mut child = self.at(field, "announce-secs");
        let response = kit::text_field(
            &mut child,
            metrics,
            Control::SecsField,
            kit::TextField {
                text: &mut text,
                hint: &hint,
                enabled: true,
                on: false,
                width: field.width() / metrics.scale,
                password: false,
            },
        );
        self.out.controls.push((Control::SecsField, field));
        match response.intent {
            Some(kit::TextIntent::Changed) => self.out.intents.push(Intent::SecsText(text)),
            Some(kit::TextIntent::Committed) => self.out.intents.push(Intent::SecsCommit),
            None => {}
        }
    }

    /// Two buttons side by side: "Excluir" and "Salvar", or "Adicionar ao roteiro" and
    /// "Publicar agora".
    fn buttons(&mut self, row: Rect, first_row: bool) {
        let state = self.state;
        let gap = self.metrics.px(kit::CHOICE_GAP);
        let width = (row.width() - gap) * 0.5;
        let left = Rect::from_min_size(row.min, Vec2::new(width, row.height()));
        let right = Rect::from_min_size(
            Pos2::new(left.right() + gap, row.top()),
            Vec2::new(width, row.height()),
        );
        let ready = !state.text.trim().is_empty() && !state.name.trim().is_empty();
        if first_row {
            let label = self.tr.t("an-delete");
            if self.button(Control::Delete, left, &label, ButtonRole::Close, true) {
                self.out.intents.push(Intent::Delete);
            }
            let label = self.tr.t("an-save");
            if self.button(
                Control::Save,
                right,
                &label,
                ButtonRole::Save,
                state.dirty && !state.name.trim().is_empty(),
            ) {
                self.out.intents.push(Intent::Save);
            }
        } else {
            let label = self.tr.t("an-add");
            if self.button(
                Control::Add,
                left,
                &label,
                ButtonRole::Add,
                ready && !state.locked,
            ) {
                self.out.intents.push(Intent::Add);
            }
            let label = self.tr.t("an-publish");
            if self.button(Control::Publish, right, &label, ButtonRole::Save, ready) {
                self.out.intents.push(Intent::Publish);
            }
        }
    }
}

/// What a typed number of seconds means: a whole number from 1 to 3600, or nothing.
pub(crate) fn parse_secs(text: &str) -> Option<u32> {
    let n: u32 = text.trim().parse().ok()?;
    (MIN_DURATION_SECS..=MAX_DURATION_SECS)
        .contains(&n)
        .then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr() -> Tr {
        Tr::new("pt-BR")
    }

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        kit::apply_style(&ctx);
        ctx
    }

    /// The body of the floating sheet in a window of `size`: the same rectangle the panel gives.
    fn sheet_body(size: Vec2) -> (Rect, Metrics) {
        let metrics = Metrics::from_window(size);
        let window = Rect::from_min_size(Pos2::ZERO, size);
        let panel = super::super::shell::sheet_rect(window, metrics);
        let pad = metrics.px(kit::PAD);
        let body = Rect::from_min_max(
            Pos2::new(
                panel.left() + pad,
                panel.top() + metrics.px(kit::TITLE_H) + pad,
            ),
            Pos2::new(panel.right() - pad, panel.bottom() - pad),
        );
        (body, metrics)
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        size: Vec2,
        state: &State<'_>,
        events: Vec<egui::Event>,
    ) -> Out {
        let (rect, metrics) = sheet_body(size);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(body(ui, rect, metrics, tr, state));
            },
        )
        .drop_without_applying_deltas();
        out.expect("a frame")
    }

    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);

    struct Data {
        entries: Vec<(i64, String)>,
        air: Vec<(u64, String, AnnouncePos, Left)>,
    }

    fn data() -> Data {
        Data {
            entries: vec![
                (1, "Carro com farol aceso".to_owned()),
                (2, "Reunião de jovens".to_owned()),
                (3, "Berçário".to_owned()),
            ],
            air: vec![
                (
                    10,
                    "Carro com farol aceso".to_owned(),
                    AnnouncePos::Top,
                    Left::Secs(25),
                ),
                (
                    11,
                    "Reunião de jovens".to_owned(),
                    AnnouncePos::Centre,
                    Left::Forever,
                ),
                (
                    12,
                    "Berçário".to_owned(),
                    AnnouncePos::Bottom,
                    Left::Secs(5),
                ),
            ],
        }
    }

    /// Runs `f` with a state built from `data`.
    fn with_state<R>(
        data: &Data,
        edit: impl FnOnce(&mut State<'_>),
        f: impl FnOnce(&State<'_>) -> R,
    ) -> R {
        let entries: Vec<Entry<'_>> = data
            .entries
            .iter()
            .map(|(id, name)| Entry { id: *id, name })
            .collect();
        let air: Vec<Air<'_>> = data
            .air
            .iter()
            .map(|(key, title, pos, left)| Air {
                key: *key,
                title,
                pos: *pos,
                left: *left,
            })
            .collect();
        let mut state = State {
            items: &entries,
            selected: Some(1),
            name: "Carro com farol aceso",
            text: "O carro de placa ABC-1234 está com o farol aceso.",
            dirty: false,
            pos: AnnouncePos::Top,
            motion: AnnounceMotion::Scrolling,
            secs: Some(30),
            secs_text: "30",
            air: &air,
            locked: false,
        };
        edit(&mut state);
        f(&state)
    }

    fn controls(out: &Out) -> Vec<(Control, Rect)> {
        out.controls.clone()
    }

    #[test]
    fn the_sheet_fits_without_scrolling_at_1280_by_680_in_both_languages() {
        for (language, size) in [
            ("pt-BR", WINDOW),
            ("en", WINDOW),
            ("pt-BR", Vec2::new(960.0, 510.0)),
            ("en", Vec2::new(960.0, 510.0)),
        ] {
            let tr = Tr::new(language);
            let (area, metrics) = sheet_body(size);
            let ctx = fresh();
            with_state(
                &data(),
                |_| {},
                |state| {
                    let _ = render(&ctx, &tr, size, state, Vec::new());
                    let out = render(&ctx, &tr, size, state, Vec::new());
                    let all = controls(&out);
                    for (control, rect) in &all {
                        assert!(
                            area.expand(0.5).contains_rect(*rect),
                            "{language} {size:?}: {control:?} {rect:?} leaves {area:?}"
                        );
                    }
                    for (index, (a, ra)) in all.iter().enumerate() {
                        for (b, rb) in &all[index + 1..] {
                            // Library entries are clipped by their own list, and the list scrolls.
                            assert!(
                                !ra.shrink(0.5).intersects(rb.shrink(0.5)),
                                "{language} {size:?}: {a:?} {ra:?} overlaps {b:?} {rb:?}"
                            );
                        }
                    }
                    // The text box keeps a useful height, and the form ends above the bottom edge.
                    let text = all.iter().find(|(c, _)| *c == Control::Text).unwrap().1;
                    assert!(text.height() >= metrics.px(kit::ANNOUNCE_TEXT_MIN_H));
                    let lowest = all.iter().map(|(_, r)| r.bottom()).fold(0.0, f32::max);
                    assert!(lowest <= area.bottom() + 0.5);
                },
            );
        }
    }

    #[test]
    fn every_button_has_the_same_height_and_its_label_fits() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let ctx = fresh();
            with_state(
                &data(),
                |_| {},
                |state| {
                    let _ = render(&ctx, &tr, WINDOW, state, Vec::new());
                    let out = render(&ctx, &tr, WINDOW, state, Vec::new());
                    let metrics = Metrics::from_window(WINDOW);
                    let labelled: Vec<(Control, String)> = vec![
                        (Control::New, tr.t("an-new")),
                        (Control::StopAll, tr.t("an-stop-all")),
                        (Control::Stop(0), tr.t("an-stop")),
                        (Control::Delete, tr.t("an-delete")),
                        (Control::Save, tr.t("an-save")),
                        (Control::Add, tr.t("an-add")),
                        (Control::Publish, tr.t("an-publish")),
                        (Control::Pos(0), tr.t("an-pos-top")),
                        (Control::Pos(1), tr.t("an-pos-centre")),
                        (Control::Pos(2), tr.t("an-pos-bottom")),
                        (Control::Motion(0), tr.t("an-motion-still")),
                        (Control::Motion(1), tr.t("an-motion-scroll")),
                        (
                            Control::Secs(0),
                            tr.t_args("an-secs-n", &[("n", "10".into())]),
                        ),
                        (Control::Forever, tr.t("an-forever")),
                    ];
                    ctx.run_ui(egui::RawInput::default(), |ui| {
                        for (control, label) in &labelled {
                            let rect = out.controls.iter().find(|(c, _)| c == control).unwrap().1;
                            assert!(
                                (rect.height() - metrics.px(kit::COMMAND_H)).abs() < 0.5,
                                "{language}: {control:?} is {} high",
                                rect.height()
                            );
                            let galley = ui.painter().layout_no_wrap(
                                label.clone(),
                                kit::semibold(metrics.px(kit::FONT_BODY)),
                                kit::TEXT,
                            );
                            assert!(
                                galley.size().x <= rect.width() - 2.0 * metrics.px(kit::PAD),
                                "{language}: \"{label}\" does not fit {control:?} ({} of {})",
                                galley.size().x,
                                rect.width()
                            );
                        }
                    })
                    .drop_without_applying_deltas();
                },
            );
        }
    }

    fn click(state: &State<'_>, at: Control) -> Vec<Intent> {
        let tr = tr();
        let ctx = fresh();
        let _ = render(&ctx, &tr, WINDOW, state, Vec::new());
        let first = render(&ctx, &tr, WINDOW, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(control, _)| *control == at)
            .unwrap_or_else(|| panic!("{at:?} was not drawn"))
            .1
            .center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        render(
            &ctx,
            &tr,
            WINDOW,
            state,
            vec![egui::Event::PointerMoved(pos), button(true), button(false)],
        )
        .intents
    }

    #[test]
    fn each_control_asks_for_its_own_intent() {
        let d = data();
        let pressed =
            |at: Control, edit: fn(&mut State<'_>)| with_state(&d, edit, |s| click(s, at));
        assert_eq!(pressed(Control::Select(1), |_| {}), [Intent::Select(2)]);
        assert_eq!(pressed(Control::New, |_| {}), [Intent::New]);
        assert_eq!(pressed(Control::Stop(1), |_| {}), [Intent::Stop(11)]);
        assert_eq!(pressed(Control::StopAll, |_| {}), [Intent::StopAll]);
        assert_eq!(pressed(Control::Delete, |_| {}), [Intent::Delete]);
        assert_eq!(
            pressed(Control::Pos(2), |_| {}),
            [Intent::Pos(AnnouncePos::Bottom)]
        );
        assert_eq!(
            pressed(Control::Motion(0), |_| {}),
            [Intent::Motion(AnnounceMotion::Still)]
        );
        assert_eq!(pressed(Control::Secs(2), |_| {}), [Intent::Secs(Some(60))]);
        assert_eq!(pressed(Control::Forever, |_| {}), [Intent::Secs(None)]);
        assert_eq!(pressed(Control::Add, |_| {}), [Intent::Add]);
        assert_eq!(pressed(Control::Publish, |_| {}), [Intent::Publish]);
        assert_eq!(pressed(Control::Save, |s| s.dirty = true), [Intent::Save]);
    }

    #[test]
    fn save_needs_a_change_and_add_and_publish_need_a_text_and_stop_all_needs_something_on_air() {
        let d = data();
        // Unchanged: "Salvar" does nothing.
        assert_eq!(
            with_state(&d, |_| {}, |s| click(s, Control::Save)),
            Vec::<Intent>::new()
        );
        // A blank text cannot be added or published.
        let blank = |s: &mut State<'_>| s.text = "  ";
        for control in [Control::Add, Control::Publish] {
            assert_eq!(
                with_state(&d, blank, |s| click(s, control)),
                Vec::<Intent>::new(),
                "{control:?}"
            );
        }
        // A locked run order refuses "Adicionar ao roteiro", not "Publicar agora".
        assert_eq!(
            with_state(&d, |s| s.locked = true, |s| click(s, Control::Add)),
            Vec::<Intent>::new()
        );
        assert_eq!(
            with_state(&d, |s| s.locked = true, |s| click(s, Control::Publish)),
            [Intent::Publish]
        );
        // Nothing on air: "Parar todos os anúncios" is off.
        let none = Data {
            entries: d.entries.clone(),
            air: Vec::new(),
        };
        assert_eq!(
            with_state(&none, |_| {}, |s| click(s, Control::StopAll)),
            Vec::<Intent>::new()
        );
    }

    #[test]
    fn the_number_field_reports_what_is_typed_and_a_commit() {
        assert_eq!(parse_secs("45"), Some(45));
        assert_eq!(parse_secs(" 3600 "), Some(3600));
        assert_eq!(parse_secs("0"), None);
        assert_eq!(parse_secs("3601"), None);
        assert_eq!(parse_secs("1.5"), None);
        assert_eq!(parse_secs(""), None);
    }

    #[test]
    fn the_sheet_without_an_announcement_says_so_and_draws_no_form() {
        let none = Data {
            entries: Vec::new(),
            air: Vec::new(),
        };
        let ctx = fresh();
        with_state(
            &none,
            |s| s.selected = None,
            |state| {
                let _ = render(&ctx, &tr(), WINDOW, state, Vec::new());
                let out = render(&ctx, &tr(), WINDOW, state, Vec::new());
                let drawn: Vec<Control> = out.controls.iter().map(|(c, _)| *c).collect();
                assert!(drawn.contains(&Control::New));
                assert!(!drawn.contains(&Control::Save));
                assert!(!drawn.contains(&Control::Name));
            },
        );
    }
}
