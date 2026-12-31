//! Configurações → Emet: connect with an address and a key, then pick a service and use it.
//!
//! Design: `docs/design/11-plugins/` (`plugins-emet-*`). Two states. Not connected: the
//! address, the access key and one blue "Conectar". Connected: who Patmos talks to with
//! "Desconectar", the coming services as rows, and one blue "Usar este culto" that brings the
//! lyrics, the media and the run order. The status line and the bar are always reserved, so a
//! button disables in place and never moves. The stored key is never shown.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Cut, Field, Icon, Metrics, Size, TextInput, TextIntent, TextRole, ThemeExt, Variant,
    Width, place, size, space,
};

use super::settings::{Control, Intent, Out};
use crate::i18n::Tr;

/// The widest the column gets, at scale 1. Wider panels leave the rest empty on the right.
pub(crate) const FORM_W: f32 = 720.0;
/// One service row.
pub(crate) const SERVICE_H: f32 = size::ROW;
/// The status line, always reserved.
pub(crate) const STATUS_H: f32 = 22.0;
/// The action row under the status line.
pub(crate) const BAR_H: f32 = size::CONTROL + 2.0 * space::MD;
/// The "Conectado a …" card.
pub(crate) const SUMMARY_H: f32 = 64.0;
/// Rows the list reserves whatever it holds; more scroll inside them.
pub(crate) const SERVICE_ROWS: usize = 6;
/// "Conectar" and "Só as letras".
pub(crate) const CONNECT_W: f32 = 160.0;
pub(crate) const DISCONNECT_W: f32 = 132.0;
pub(crate) const USE_W: f32 = 200.0;
/// The date at the right of a row.
pub(crate) const WHEN_W: f32 = 180.0;
/// The "próximo" pill.
pub(crate) const PILL_W: f32 = 64.0;
pub(crate) const PILL_H: f32 = 18.0;
/// The progress bar along the status line's bottom.
pub(crate) const THIN: f32 = 3.0;
/// "Comparar: <título>" under the report, and how many at most: the rest are compared from
/// the song.
const COMPARE_W: f32 = 320.0;
const COMPARE_MOST: usize = 3;

/// Configurações → Emet.
pub(crate) struct EmetIn {
    pub connection: Connection,
    pub services: Vec<ServiceIn>,
    pub chosen: Option<usize>,
    pub status: Line,
    /// The songs of the report that changed on both sides.
    pub compare: Vec<String>,
}

pub(crate) enum Connection {
    /// The address and the key as typed; `busy` while Emet is asked who the key is.
    Not {
        address: String,
        key: String,
        busy: bool,
    },
    /// The church the key belongs to, and the host without "https://".
    Yes { church: String, host: String },
}

pub(crate) struct ServiceIn {
    pub name: String,
    /// "dom 20 dez · 19:00", local time.
    pub when: String,
    /// The next service from now.
    pub next: bool,
}

/// The status line: already sentences, never the key.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Line {
    None,
    Quiet(String),
    /// What runs, and how far it got (0 to 1).
    Working(String, f32),
    Done(String),
    Failed(String),
}

impl Line {
    fn working(&self) -> bool {
        matches!(self, Self::Working(..))
    }
}

pub(super) fn body(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: &EmetIn,
    out: &mut Out,
) {
    let width = rect.width().min(metrics.px(FORM_W));
    let column = Rect::from_min_size(rect.min, Vec2::new(width, rect.height()));
    let mut page_ui = Page { metrics, tr, out };
    match &page.connection {
        Connection::Not { address, key, busy } => {
            page_ui.connect(ui, column, address, key, *busy, &page.status);
        }
        Connection::Yes { church, host } => page_ui.connected(ui, column, church, host, page),
    }
}

struct Page<'a> {
    metrics: Metrics,
    tr: &'a Tr,
    out: &'a mut Out,
}

impl Page<'_> {
    fn button(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        control: Control,
        button: Button<'_>,
        width: f32,
        intent: Intent,
    ) {
        let mut at = place(ui, rect, control);
        let pressed = button
            .width(Width::Fixed(width))
            .show(&mut at, self.metrics, control)
            .intent
            .is_some();
        self.out.controls.push((control, rect));
        if pressed {
            self.out.intents.push(intent);
        }
    }

    /// One labelled text field with its help under it. Returns the text when it changed.
    #[allow(
        clippy::too_many_arguments,
        reason = "one field's words and state, at two call sites"
    )]
    fn text_field(
        &mut self,
        ui: &mut egui::Ui,
        cut: &mut Cut,
        control: Control,
        label: &str,
        help: &str,
        hint: &str,
        value: &str,
        password: bool,
        enabled: bool,
    ) -> Option<String> {
        let metrics = self.metrics;
        let field = Field {
            label,
            help: Some(help),
            ..Field::default()
        };
        let at = cut.top(metrics.px(field.height(size::CONTROL)));
        let width = at.width() / metrics.scale;
        let mut text = value.to_owned();
        let mut form = place(ui, at, control);
        let shown = field.show(
            &mut form,
            metrics,
            control,
            width,
            size::CONTROL,
            |ui, rect, invalid| {
                patmos_kit::edit_in(
                    ui,
                    metrics,
                    rect,
                    TextInput {
                        text: &mut text,
                        hint,
                        enabled,
                        on: false,
                        width: rect.width() / metrics.scale,
                        password,
                        number: false,
                        focus: false,
                        select_all: false,
                        invalid,
                    },
                )
            },
        );
        self.out.controls.push((control, shown.control));
        (shown.inner.intent == Some(TextIntent::Changed)).then_some(text)
    }

    // -----------------------------------------------------------------------------------------
    // Not connected

    fn connect(
        &mut self,
        ui: &mut egui::Ui,
        column: Rect,
        address: &str,
        key: &str,
        busy: bool,
        status: &Line,
    ) {
        let (metrics, tr) = (self.metrics, self.tr);
        let theme = ui.theme();
        let mut cut = Cut::new(column);
        let intro = cut.top(metrics.px(size::ROW));
        patmos_kit::paint_text(
            ui,
            intro,
            &tr.t("emet-intro"),
            metrics.font(TextRole::Body),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        if let Some(text) = self.text_field(
            ui,
            &mut cut,
            Control::EmetBase,
            &tr.t("emet-address"),
            &tr.t("emet-address-help"),
            &tr.t("emet-address-hint"),
            address,
            false,
            !busy,
        ) {
            self.out.intents.push(Intent::EmetBase(text));
        }
        let _ = cut.top(metrics.space(space::MD));
        if let Some(text) = self.text_field(
            ui,
            &mut cut,
            Control::EmetKey,
            &tr.t("emet-key"),
            &tr.t("emet-key-help"),
            &tr.t("emet-key-hint"),
            key,
            true,
            !busy,
        ) {
            self.out.intents.push(Intent::EmetKey(text));
        }
        let _ = cut.top(metrics.space(space::MD));
        let line = cut.top(metrics.px(STATUS_H));
        status_line(ui, line, metrics, status);
        let _ = cut.top(metrics.space(space::SM));
        let row = cut.top(metrics.px(size::CONTROL));
        let button = Rect::from_min_size(row.min, Vec2::new(metrics.px(CONNECT_W), row.height()));
        let ready = !busy && !address.trim().is_empty() && !key.trim().is_empty();
        let label = tr.t("emet-connect");
        self.button(
            ui,
            button,
            Control::EmetConnect,
            Button::new(&label).variant(Variant::Default).enabled(ready),
            CONNECT_W,
            Intent::EmetConnect,
        );
    }

    // -----------------------------------------------------------------------------------------
    // Connected

    fn connected(
        &mut self,
        ui: &mut egui::Ui,
        column: Rect,
        church: &str,
        host: &str,
        page: &EmetIn,
    ) {
        let (metrics, tr) = (self.metrics, self.tr);
        let theme = ui.theme();
        let mut cut = Cut::new(column);
        let summary = cut.top(metrics.px(SUMMARY_H));
        self.summary(ui, summary, church, host, page.status.working());
        let _ = cut.top(metrics.space(space::LG));
        let heading = cut.top(metrics.px(size::CAPTION_H));
        patmos_kit::paint_text(
            ui,
            heading,
            &tr.t("emet-coming"),
            metrics.strong(TextRole::Caption),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        let _ = cut.top(metrics.space(space::XS));
        // The list has room for a fixed number of services and the bar sits right under it,
        // so the actions stay in one place whatever the list holds.
        let list = cut.top(list_height(metrics));
        let _ = cut.top(metrics.space(space::MD));
        let bar = cut.top(metrics.px(BAR_H + STATUS_H));
        self.out.controls.push((Control::EmetList, list));
        self.services(ui, list, page);
        self.bar(ui, bar, page);
        let _ = cut.top(metrics.space(space::MD));
        for (index, song) in page.compare.iter().take(COMPARE_MOST).enumerate() {
            let row = cut.top(metrics.px(size::CONTROL_SM));
            let _ = cut.top(metrics.space(space::XS));
            let label = self.tr.t_args("compare-song", &[("song", song.clone())]);
            let width = COMPARE_W.min(row.width() / metrics.scale);
            let button = Rect::from_min_size(row.min, Vec2::new(metrics.px(width), row.height()));
            self.button(
                ui,
                button,
                Control::EmetCompare(index),
                Button::new(&label)
                    .variant(Variant::Secondary)
                    .size(Size::Sm),
                width,
                Intent::EmetCompare(index),
            );
        }
    }

    fn summary(&mut self, ui: &mut egui::Ui, summary: Rect, church: &str, host: &str, busy: bool) {
        let (metrics, tr) = (self.metrics, self.tr);
        let theme = ui.theme();
        let inner = patmos_kit::Card::inner(summary, metrics);
        let _ = patmos_kit::Card::new().show(ui, metrics, summary, "emet-summary", |_, _| {});
        let icon_w = metrics.px(size::ICON);
        let icon = Rect::from_center_size(
            Pos2::new(inner.left() + icon_w * 0.5, inner.center().y),
            Vec2::splat(icon_w),
        );
        patmos_kit::paint_icon(ui, icon, Icon::CheckCircle, metrics, theme.status.good);
        let button_w = metrics.px(DISCONNECT_W);
        let text = Rect::from_min_max(
            Pos2::new(icon.right() + metrics.space(space::MD), inner.top()),
            Pos2::new(
                inner.right() - button_w - metrics.space(space::MD),
                inner.bottom(),
            ),
        );
        let middle = text.center().y;
        let top = Rect::from_min_max(text.min, Pos2::new(text.right(), middle));
        let bottom = Rect::from_min_max(Pos2::new(text.left(), middle), text.max);
        patmos_kit::paint_text(
            ui,
            top,
            &tr.t_args("emet-connected", &[("church", church.to_owned())]),
            metrics.strong(TextRole::Body),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let detail = format!("{host} · {}", tr.t("emet-reads-only"));
        patmos_kit::paint_text(
            ui,
            bottom,
            &detail,
            metrics.font(TextRole::Small),
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        let button = Rect::from_min_size(
            Pos2::new(
                inner.right() - button_w,
                inner.center().y - metrics.px(size::CONTROL_SM) * 0.5,
            ),
            Vec2::new(button_w, metrics.px(size::CONTROL_SM)),
        );
        let label = tr.t("emet-disconnect");
        self.button(
            ui,
            button,
            Control::EmetDisconnect,
            Button::new(&label)
                .variant(Variant::Outline)
                .size(Size::Sm)
                .enabled(!busy),
            DISCONNECT_W,
            Intent::EmetDisconnect,
        );
    }

    fn services(&mut self, ui: &mut egui::Ui, list: Rect, page: &EmetIn) {
        let (metrics, tr) = (self.metrics, self.tr);
        let row_h = metrics.px(SERVICE_H);
        let gap = metrics.space(space::XS);
        if page.services.is_empty() {
            patmos_kit::paint_text(
                ui,
                Rect::from_min_size(list.min, Vec2::new(list.width(), row_h)),
                &tr.t("emet-none"),
                metrics.font(TextRole::Body),
                ui.theme().text.muted,
                Align2::LEFT_CENTER,
            );
            return;
        }
        let count = page.services.len() as f32;
        let content_h = (count * (row_h + gap) - gap).max(0.0);
        let busy = page.status.working();
        let mut child = place(ui, list, "emet-services");
        child.set_clip_rect(list);
        // The list scrolls by design: it is not the page scroll the fit test measures.
        let _ = egui::ScrollArea::vertical()
            .id_salt("emet-services-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let (area, _) = ui
                    .allocate_exact_size(Vec2::new(list.width(), content_h), egui::Sense::hover());
                for (index, service) in page.services.iter().enumerate() {
                    let top = area.top() + index as f32 * (row_h + gap);
                    let row = Rect::from_min_size(
                        Pos2::new(area.left(), top),
                        Vec2::new(area.width(), row_h),
                    );
                    let chosen = page.chosen == Some(index);
                    if self.service_row(ui, row, index, service, chosen, busy) {
                        self.out.intents.push(Intent::EmetPick(index));
                    }
                }
            });
    }

    /// One service. Returns whether it was clicked.
    fn service_row(
        &mut self,
        ui: &mut egui::Ui,
        row: Rect,
        index: usize,
        service: &ServiceIn,
        chosen: bool,
        busy: bool,
    ) -> bool {
        let (metrics, tr) = (self.metrics, self.tr);
        let theme = ui.theme();
        let hit = ui.interact(
            row,
            egui::Id::unique(("emet-service", index)),
            if busy {
                egui::Sense::hover()
            } else {
                egui::Sense::click()
            },
        );
        let hit = if busy {
            hit
        } else {
            hit.on_hover_cursor(egui::CursorIcon::PointingHand)
        };
        hit.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, !busy, chosen, &service.name)
        });
        self.out.controls.push((Control::EmetService(index), row));
        let corner = CornerRadius::same(metrics.radius(patmos_kit::radius::MD));
        let (fill, border) = if chosen {
            (theme.accent.wash, theme.accent.base)
        } else if hit.hovered() && !busy {
            (theme.surface.card, theme.border.control)
        } else {
            (theme.surface.card, theme.border.subtle)
        };
        ui.painter().rect(
            row,
            corner,
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let pad = metrics.space(space::LG);
        let inner = row.shrink2(Vec2::new(pad, 0.0));
        let when_w = metrics.px(WHEN_W);
        let when = Rect::from_min_max(Pos2::new(inner.right() - when_w, inner.top()), inner.max);
        patmos_kit::paint_text(
            ui,
            when,
            &service.when,
            metrics.font(TextRole::Body),
            theme.text.soft,
            Align2::RIGHT_CENTER,
        );
        let mut name = Rect::from_min_max(inner.min, Pos2::new(when.left(), inner.bottom()));
        if service.next {
            let pill_w = metrics.px(PILL_W);
            let pill = Rect::from_min_size(
                Pos2::new(
                    name.right() - pill_w,
                    row.center().y - metrics.px(PILL_H) * 0.5,
                ),
                Vec2::new(pill_w, metrics.px(PILL_H)),
            );
            ui.painter().rect_filled(
                pill,
                CornerRadius::same(metrics.radius(patmos_kit::radius::FULL)),
                theme.surface.control,
            );
            patmos_kit::paint_text(
                ui,
                pill,
                &tr.t("emet-next"),
                metrics.strong(TextRole::Small),
                theme.text.soft,
                Align2::CENTER_CENTER,
            );
            name.max.x = pill.left() - metrics.space(space::MD);
        }
        patmos_kit::paint_text(
            ui,
            name,
            &service.name,
            if chosen {
                metrics.strong(TextRole::Body)
            } else {
                metrics.font(TextRole::Body)
            },
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        hit.clicked() && !busy
    }

    /// The status over the hint and the two actions.
    fn bar(&mut self, ui: &mut egui::Ui, bar: Rect, page: &EmetIn) {
        let (metrics, tr) = (self.metrics, self.tr);
        let line = Rect::from_min_size(bar.min, Vec2::new(bar.width(), metrics.px(STATUS_H)));
        let actions = Rect::from_min_max(Pos2::new(bar.left(), line.bottom()), bar.max);
        status_line(ui, line, metrics, &page.status);
        let busy = page.status.working();
        let half = metrics.px(size::CONTROL) * 0.5;
        let row = Rect::from_min_max(
            Pos2::new(actions.left(), actions.center().y - half),
            Pos2::new(actions.right(), actions.center().y + half),
        );
        let use_rect = Rect::from_min_size(
            Pos2::new(row.right() - metrics.px(USE_W), row.top()),
            Vec2::new(metrics.px(USE_W), row.height()),
        );
        let lyrics_rect = Rect::from_min_size(
            Pos2::new(
                use_rect.left() - metrics.space(space::MD) - metrics.px(CONNECT_W),
                row.top(),
            ),
            Vec2::new(metrics.px(CONNECT_W), row.height()),
        );
        let label = tr.t("emet-lyrics-only");
        self.button(
            ui,
            lyrics_rect,
            Control::EmetLyricsOnly,
            Button::new(&label).variant(Variant::Outline).enabled(!busy),
            CONNECT_W,
            Intent::EmetLyricsOnly,
        );
        let label = tr.t("emet-use");
        self.button(
            ui,
            use_rect,
            Control::EmetUse,
            Button::new(&label)
                .variant(Variant::Default)
                .enabled(!busy && page.chosen.is_some()),
            USE_W,
            Intent::EmetUse,
        );
        let hint = Rect::from_min_max(
            row.min,
            Pos2::new(lyrics_rect.left() - metrics.space(space::MD), row.bottom()),
        );
        patmos_kit::paint_text(
            ui,
            hint,
            &tr.t("emet-use-hint"),
            metrics.font(TextRole::Small),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
    }
}

/// The list's height: always `SERVICE_ROWS` rows, whatever it holds.
pub(crate) fn list_height(metrics: Metrics) -> f32 {
    SERVICE_ROWS as f32 * metrics.px(SERVICE_H)
        + (SERVICE_ROWS as f32 - 1.0) * metrics.space(space::XS)
}

/// One line that says how things stand. A failure has a warning icon and always says what to
/// do; work in progress has a thin bar under its words.
fn status_line(ui: &egui::Ui, line: Rect, metrics: Metrics, status: &Line) {
    let theme = ui.theme();
    let icon_w = metrics.px(size::ICON);
    let (icon, text, color) = match status {
        Line::None => return,
        Line::Quiet(text) => (None, text.as_str(), theme.text.muted),
        Line::Working(text, _) => (None, text.as_str(), theme.text.soft),
        Line::Done(text) => (Some(Icon::CheckCircle), text.as_str(), theme.text.soft),
        Line::Failed(text) => (Some(Icon::Warning), text.as_str(), theme.tones.danger.fill),
    };
    let mut words = line;
    if let Some(icon) = icon {
        let cell = Rect::from_center_size(
            Pos2::new(line.left() + icon_w * 0.5, line.center().y),
            Vec2::splat(icon_w),
        );
        let tint = if matches!(status, Line::Done(_)) {
            theme.status.good
        } else {
            color
        };
        patmos_kit::paint_icon(ui, cell, icon, metrics, tint);
        words.min.x = cell.right() + metrics.space(space::SM);
    }
    patmos_kit::paint_text(
        ui,
        words,
        text,
        metrics.font(TextRole::Small),
        color,
        Align2::LEFT_CENTER,
    );
    if let Line::Working(_, done) = status {
        let track = Rect::from_min_size(
            Pos2::new(line.left(), line.bottom() - metrics.px(THIN)),
            Vec2::new(line.width(), metrics.px(THIN)),
        );
        ui.painter()
            .rect_filled(track, metrics.radius(2), theme.border.control);
        let filled = Rect::from_min_size(
            track.min,
            Vec2::new(track.width() * done.clamp(0.0, 1.0), track.height()),
        );
        ui.painter()
            .rect_filled(filled, metrics.radius(2), theme.accent.base);
    }
}
