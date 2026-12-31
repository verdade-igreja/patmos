//! Configurações → Emet: connect with an address and a key.
//!
//! Design: `docs/design/11-plugins/` (`plugins-emet-*`), less the services, which are in
//! Roteiros ([`super::run_setup`]). Two states. Not connected: the address, the access key and
//! one blue "Conectar". Connected: who Patmos talks to with "Desconectar", and where the
//! services are. The status line is always reserved. The stored key is never shown.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::{
    Button, Cut, Field, Icon, Metrics, Size, TextInput, TextIntent, TextRole, ThemeExt, Variant,
    Width, place, size, space,
};

use super::settings::{Control, Intent, Out};
use crate::i18n::Tr;

/// The widest the column gets, at scale 1. Wider panels leave the rest empty on the right.
pub(crate) const FORM_W: f32 = 720.0;
/// The status line, always reserved.
pub(crate) const STATUS_H: f32 = 22.0;
/// The "Conectado a …" card.
pub(crate) const SUMMARY_H: f32 = 64.0;
/// "Conectar".
pub(crate) const CONNECT_W: f32 = 160.0;
pub(crate) const DISCONNECT_W: f32 = 132.0;
/// The progress bar along the status line's bottom.
pub(crate) const THIN: f32 = 3.0;

/// Configurações → Emet.
pub(crate) struct EmetIn {
    pub connection: Connection,
    pub status: Line,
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
        let line = cut.top(metrics.px(size::CONTROL_SM));
        patmos_kit::paint_text(
            ui,
            line,
            &tr.t("emet-in-roteiros"),
            metrics.font(TextRole::Body),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
        let _ = cut.top(metrics.space(space::MD));
        let line = cut.top(metrics.px(STATUS_H));
        status_line(ui, line, metrics, &page.status);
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
