//! The "Roteiros" page: the run orders on the left, "Novo roteiro" on the right, "Criar
//! roteiro" in the foot.
//!
//! Every rectangle comes from the page's size alone: the cards, the fields and the foot keep
//! their place whatever is chosen. Only colours and texts change.

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, Vec2};
use patmos_kit::{
    self, Button, Icon, IconButton, Metrics, TextInput, TextRole, ThemeExt, Variant, Width, place,
    size, space,
};

use super::super::page::Parts;
use super::super::purpose::{Purpose, PurposeExt};
use super::{Confirm, Control, Intent, OrdersIn, Out, RunEntry, Start};
use crate::i18n::Tr;
use patmos_kit::arrows;

const LIST_SHARE: f32 = 0.34;
const LIST_MAX_W: f32 = 380.0;
const ROW_H: f32 = 52.0;
const CARD_H: f32 = 64.0;
const CARD_MIN_W: f32 = 220.0;
const CARD_MAX_ACROSS: usize = 3;
const LABEL_W: f32 = 96.0;
const DAY_W: f32 = 168.0;
const CELL_W: f32 = 88.0;
const OTHER_W: f32 = 96.0;
const NAME_W: f32 = 380.0;
const MAIN_W: f32 = 220.0;
const TAG_H: f32 = 18.0;
const MENU_W: f32 = 200.0;

/// Draws the page in `parts`: the list and the form in the body, the hint and "Criar roteiro"
/// in the foot. A question is asked over it; the page answers nothing else meanwhile.
pub(in super::super) fn show(
    ui: &mut egui::Ui,
    parts: Parts,
    m: Metrics,
    tr: &Tr,
    state: &OrdersIn,
) -> Out<Intent> {
    let mut out = Out::new();
    let body = parts.body.shrink(m.space(space::LG));
    if body.width() > 0.0 && body.height() > 0.0 {
        let list_w = (body.width() * LIST_SHARE).min(m.px(LIST_MAX_W));
        let list = Rect::from_min_size(body.min, Vec2::new(list_w, body.height()));
        let form = Rect::from_min_max(
            Pos2::new(list.right() + m.space(space::XL), body.top()),
            body.max,
        );
        let line_x = list.right() + m.space(space::XL) * 0.5;
        ui.painter().vline(
            line_x,
            body.y_range(),
            Stroke::new(1.0, ui.theme().border.subtle),
        );
        run_list(ui, list, m, tr, state, &mut out);
        if form.width() > 0.0 {
            new_form(ui, form, m, tr, state, &mut out);
        }
    }
    foot(ui, parts.foot, m, tr, state, &mut out);
    if let Some(which) = state.confirm {
        out.intents.clear();
        confirm(ui, m, tr, which, &mut out);
        return out;
    }
    let enter = state.ready
        && !ui.ctx().any_popup_open()
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
    if enter {
        out.intents.push(if state.editing.is_some() {
            Intent::SaveRun
        } else {
            Intent::Create
        });
    }
    out
}

fn confirm(ui: &mut egui::Ui, m: Metrics, tr: &Tr, which: Confirm, out: &mut Out<Intent>) {
    let (title, body) = match which {
        Confirm::Create => ("setup-confirm-create", "setup-confirm-create-body"),
        Confirm::Open => ("setup-confirm-open", "setup-confirm-open-body"),
    };
    let (title, body) = (tr.t(title), tr.t(body));
    let (yes, no) = (tr.t("setup-confirm-yes"), tr.t("setup-confirm-no"));
    let response = patmos_kit::confirm(
        ui.ctx(),
        m,
        "setup-confirm-dialog",
        patmos_kit::Confirm {
            title: &title,
            body: &body,
            confirm_label: &yes,
            cancel_label: &no,
            danger: false,
        },
    );
    out.controls.push((Control::Yes, response.confirm));
    out.controls.push((Control::No, response.cancel));
    match response.intent {
        Some(patmos_kit::ConfirmIntent::Confirm) => out.intents.push(Intent::ConfirmYes),
        Some(patmos_kit::ConfirmIntent::Cancel) => out.intents.push(Intent::ConfirmNo),
        None => {}
    }
}

/// "PRÓXIMOS" and "ANTERIORES", each run order a row. It scrolls when they do not fit.
fn run_list(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &OrdersIn,
    out: &mut Out<Intent>,
) {
    let mut intents = Vec::new();
    let mut controls = Vec::new();
    let width = rect.width();
    let mut child = place(ui, rect, "orders-list");
    patmos_kit::scroll_y(&mut child, "orders-list-scroll", |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let mut index = 0;
        let list = egui::Id::unique("orders-arrows");
        let scope = ui.scope_id();
        let total = state.upcoming.len() + state.past.len();
        let moved = arrows::moved(ui, list, total, 1, |at| scope.with(("orders-run", at)));
        for (caption, runs) in [
            ("orders-upcoming", &state.upcoming),
            ("orders-past", &state.past),
        ] {
            let caption = tr.t(caption);
            patmos_kit::section_header(ui, m, ("orders-caption", index), &caption);
            if runs.is_empty() {
                let (line, _) =
                    ui.allocate_exact_size(Vec2::new(width, m.px(size::CONTROL)), Sense::hover());
                patmos_kit::paint_text(
                    ui,
                    line,
                    &tr.t("orders-none"),
                    m.font(TextRole::Small),
                    ui.theme().text.muted,
                    Align2::LEFT_CENTER,
                );
            }
            for run in runs.iter() {
                let (row, _) =
                    ui.allocate_exact_size(Vec2::new(width, m.px(ROW_H)), Sense::hover());
                ui.add_space(m.space(space::XS));
                if moved.is_some_and(|moved| moved.to == index) {
                    arrows::reveal(ui, row);
                }
                let dots = paint_run(ui, row, m, tr, index, run, &mut intents);
                controls.push((Control::Run(index), row));
                controls.push((Control::Menu(index), dots));
                index += 1;
            }
            ui.add_space(m.space(space::MD));
        }
    });
    out.intents.extend(intents);
    out.controls.extend(controls);
}

/// One run order: its name over its day; amber with "aberto" when it is the open one. A click
/// opens it; its "⋯" (or a right click) holds what else can be done. Returns the "⋯".
fn paint_run(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    index: usize,
    run: &RunEntry,
    intents: &mut Vec<Intent>,
) -> Rect {
    let side = m.px(size::CONTROL);
    let dots = Rect::from_min_size(
        Pos2::new(
            rect.right() - m.space(space::XS) - side,
            rect.center().y - side * 0.5,
        ),
        Vec2::splat(side),
    );
    let body = Rect::from_min_max(rect.min, Pos2::new(dots.left(), rect.bottom()));
    let response = ui
        .interact(
            body,
            ui.scope_id().with(("orders-run", index)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    arrows::row(egui::Id::unique("orders-arrows"), index, 1, &response);
    let theme = ui.theme();
    let (fill, border) = if run.current {
        (egui::Color32::TRANSPARENT, theme.emphasis)
    } else if response.hovered() {
        (theme.surface.hover, egui::Color32::TRANSPARENT)
    } else {
        (egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT)
    };
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(m.radius(patmos_kit::radius::MD)),
        fill,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let pad = m.space(space::MD);
    let mut right = dots.left() - m.space(space::XS);
    if run.current {
        let text = tr.t("orders-open-tag");
        let font = m.font(TextRole::Small);
        let wide = ui
            .painter()
            .layout_no_wrap(text.clone(), font.clone(), theme.emphasis)
            .size()
            .x
            + 2.0 * m.space(space::SM);
        let tag = Rect::from_min_size(
            Pos2::new(right - wide, rect.center().y - m.px(TAG_H) * 0.5),
            Vec2::new(wide, m.px(TAG_H)),
        );
        patmos_kit::paint_text(
            ui,
            tag,
            &text,
            font,
            theme.text.muted,
            Align2::CENTER_CENTER,
        );
        right = tag.left() - m.space(space::SM);
    }
    let words = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.top()),
        Pos2::new(right.max(rect.left() + pad), rect.bottom()),
    );
    two_lines(ui, words, m, &run.name, &run.when, theme.text.primary);
    arrows::ring(ui, rect, m, m.radius(patmos_kit::radius::MD), &response);
    if response.clicked() {
        intents.push(Intent::Open(run.id));
    }
    let mut more_ui = place(ui, dots, ("orders-more", index));
    let more = IconButton::new(Icon::Dots, &tr.t("orders-more"))
        .variant(Variant::Ghost)
        .show(&mut more_ui, m, ("orders-more-button", index));
    let id = egui::Id::unique(("orders-run-menu", run.id));
    if more.intent.is_some() {
        egui::Popup::toggle_id(ui.ctx(), id);
    }
    if response.secondary_clicked() {
        egui::Popup::open_id(ui.ctx(), id);
    }
    if !egui::Popup::is_id_open(ui.ctx(), id) {
        return dots;
    }
    let popup = egui::Popup::new(id, ui.ctx().clone(), dots, ui.layer_id())
        .align(egui::RectAlign::BOTTOM_END)
        .open_memory(None);
    let mut picked = None;
    patmos_kit::Menu::new(MENU_W).show(popup, m, &response.theme(), |menu| {
        for (label, intent) in [
            ("setup-open", Intent::Open(run.id)),
            ("setup-copy", Intent::Start(Start::Copy(run.id))),
            (
                "orders-rename",
                Intent::EditRun {
                    id: run.id,
                    name: true,
                },
            ),
            (
                "orders-reschedule",
                Intent::EditRun {
                    id: run.id,
                    name: false,
                },
            ),
        ] {
            if menu.item(&tr.t(label)).show().intent.is_some() {
                picked = Some(intent);
                menu.close();
            }
        }
        let delete = menu
            .item(&tr.t("orders-delete"))
            .separator(true)
            .danger(true)
            .enabled(run.can_delete)
            .show();
        if delete.intent.is_some() {
            picked = Some(Intent::DeleteRun(run.id));
            menu.close();
        }
    });
    intents.extend(picked);
    dots
}

/// A strong first line over a small muted second one, both cut to fit.
fn two_lines(
    ui: &egui::Ui,
    rect: Rect,
    m: Metrics,
    first: &str,
    second: &str,
    color: egui::Color32,
) {
    let half = rect.height() * 0.5;
    let strong = m.strong(TextRole::Body);
    let top = patmos_kit::ellipsize(ui, first, strong.clone(), rect.width());
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + half)),
        &top,
        strong,
        color,
        Align2::LEFT_BOTTOM,
    );
    let small = m.font(TextRole::Small);
    let bottom = patmos_kit::ellipsize(ui, second, small.clone(), rect.width());
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(Pos2::new(rect.left(), rect.top() + half), rect.max),
        &bottom,
        small,
        ui.theme().text.muted,
        Align2::LEFT_TOP,
    );
}

/// "Novo roteiro": the start cards, "Editar modelos…", then Dia, Horário and Nome.
fn new_form(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &OrdersIn,
    out: &mut Out<Intent>,
) {
    let mut intents = Vec::new();
    let mut controls = Vec::new();
    let width = rect.width();
    let mut child = place(ui, rect, "orders-form");
    patmos_kit::scroll_y(&mut child, "orders-form-scroll", |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        if state.editing.is_some() {
            patmos_kit::section_header(ui, m, "orders-editing", &tr.t("orders-editing"));
            ui.add_space(m.space(space::SM));
            fields(ui, width, m, tr, state, &mut intents, &mut controls);
            return;
        }
        patmos_kit::section_header(ui, m, "orders-new", &tr.t("orders-new"));
        cards(ui, width, m, tr, state, &mut intents, &mut controls);
        ui.add_space(m.space(space::SM));
        let (line, _) =
            ui.allocate_exact_size(Vec2::new(width, m.px(size::CONTROL)), Sense::hover());
        let label = tr.t("orders-edit-templates");
        let link_font = m.font(TextRole::Small);
        let link_w = ui
            .painter()
            .layout_no_wrap(label.clone(), link_font.clone(), ui.theme().accent.base)
            .size()
            .x
            .min(width);
        let link = Rect::from_min_size(line.min, Vec2::new(link_w, line.height()));
        let response = ui
            .interact(
                link,
                ui.scope_id().with("orders-edit-templates"),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let ink = if response.hovered() {
            ui.theme().accent.light
        } else {
            ui.theme().accent.base
        };
        patmos_kit::paint_text(ui, link, &label, link_font, ink, Align2::LEFT_CENTER);
        if response.clicked() {
            intents.push(Intent::EditTemplates);
        }
        controls.push((Control::EditTemplates, link));
        ui.add_space(m.space(space::LG));
        fields(ui, width, m, tr, state, &mut intents, &mut controls);
    });
    out.intents.extend(intents);
    out.controls.extend(controls);
}

/// The templates, "Em branco" and the copy, as cards in rows of up to three.
fn cards(
    ui: &mut egui::Ui,
    width: f32,
    m: Metrics,
    tr: &Tr,
    state: &OrdersIn,
    intents: &mut Vec<Intent>,
    controls: &mut Vec<(Control, Rect)>,
) {
    let gap = m.space(space::SM);
    let across = ((width + gap) / (m.px(CARD_MIN_W) + gap))
        .floor()
        .clamp(1.0, CARD_MAX_ACROSS as f32) as usize;
    let card_w = (width - gap * (across - 1) as f32) / across as f32;
    let none = tr.t("orders-no-sections");
    let mut cards: Vec<(String, String, Option<Start>)> = state
        .templates
        .iter()
        .map(|template| {
            let detail = if template.sections.is_empty() {
                none.clone()
            } else {
                template.sections.join(" · ")
            };
            (
                template.name.clone(),
                detail,
                Some(Start::Template(template.id)),
            )
        })
        .collect();
    cards.push((tr.t("setup-mode-blank"), none.clone(), Some(Start::Blank)));
    // One card for copying: the latest run order of the day's weekday, or the one chosen
    // with "Copiar" in the list.
    cards.push(match (&state.copy_of, state.start, &state.last) {
        (Some((name, when)), Start::Copy(id), _) => (
            tr.t_args("orders-copy-of", &[("name", name.clone())]),
            when.clone(),
            Some(Start::Copy(id)),
        ),
        (_, _, Some(last)) => (
            tr.t("orders-copy-last"),
            format!("{} · {}", last.name, last.when),
            Some(Start::Copy(last.id)),
        ),
        _ => (tr.t("orders-copy-last"), tr.t("orders-copy-none"), None),
    });
    let rows = cards.len().div_ceil(across);
    let (area, _) = ui.allocate_exact_size(
        Vec2::new(width, rows as f32 * m.px(CARD_H) + (rows - 1) as f32 * gap),
        Sense::hover(),
    );
    for (index, (title, detail, start)) in cards.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(
                area.left() + (index % across) as f32 * (card_w + gap),
                area.top() + (index / across) as f32 * (m.px(CARD_H) + gap),
            ),
            Vec2::new(card_w, m.px(CARD_H)),
        );
        controls.push((Control::Card(index), rect));
        let chosen = start == Some(state.start);
        let response = ui.interact(
            rect,
            ui.scope_id().with(("orders-card", index)),
            if start.is_some() {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let theme = ui.theme();
        let hover = start.is_some() && response.hovered();
        let (fill, border, text) = if chosen {
            (theme.accent.bg, theme.accent.base, theme.text.primary)
        } else if hover {
            (
                theme.surface.hover,
                theme.border.control,
                theme.text.primary,
            )
        } else if start.is_some() {
            (theme.surface.card, theme.border.subtle, theme.text.primary)
        } else {
            (
                egui::Color32::TRANSPARENT,
                theme.border.subtle,
                theme.text.muted,
            )
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(m.radius(patmos_kit::radius::MD)),
            fill,
            Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
        let inner = rect.shrink2(Vec2::new(m.space(space::MD), m.space(space::SM)));
        two_lines(ui, inner, m, &title, &detail, text);
        if let Some(start) = start
            && response.clicked()
        {
            intents.push(Intent::Start(start));
        }
    }
}

/// Dia, Horário and Nome, each a label and its control.
fn fields(
    ui: &mut egui::Ui,
    width: f32,
    m: Metrics,
    tr: &Tr,
    state: &OrdersIn,
    intents: &mut Vec<Intent>,
    controls: &mut Vec<(Control, Rect)>,
) {
    let control = m.px(size::CONTROL);
    let gap = m.space(space::SM);
    let line = |ui: &mut egui::Ui, label: &str| -> Rect {
        let (row, _) = ui.allocate_exact_size(Vec2::new(width, control), Sense::hover());
        ui.add_space(m.space(space::MD));
        let label_rect = Rect::from_min_size(row.min, Vec2::new(m.px(LABEL_W), control));
        patmos_kit::paint_text(
            ui,
            label_rect,
            label,
            m.font(TextRole::Body),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        Rect::from_min_max(Pos2::new(label_rect.right(), row.top()), row.max)
    };

    // Dia: ‹ dom 29 dez ›
    let at = line(ui, &tr.t("orders-day"));
    let back = Rect::from_min_size(at.min, Vec2::splat(control));
    let day = Rect::from_min_size(
        Pos2::new(back.right() + gap, at.top()),
        Vec2::new(m.px(DAY_W), control),
    );
    let on = Rect::from_min_size(Pos2::new(day.right() + gap, at.top()), Vec2::splat(control));
    for (rect, icon, tip, which, step) in [
        (
            back,
            Icon::CaretLeft,
            "orders-day-back",
            Control::DayBack,
            -1,
        ),
        (on, Icon::CaretRight, "orders-day-on", Control::DayOn, 1),
    ] {
        let mut place_ui = place(ui, rect, ("orders-step", step));
        if IconButton::new(icon, &tr.t(tip))
            .show(&mut place_ui, m, ("orders-step-button", step))
            .intent
            .is_some()
        {
            intents.push(Intent::Day(step));
        }
        controls.push((which, rect));
    }
    let theme = ui.theme();
    ui.painter().rect(
        day,
        egui::CornerRadius::same(m.radius(patmos_kit::radius::MD)),
        theme.surface.control,
        Stroke::new(1.0, theme.border.subtle),
        egui::StrokeKind::Inside,
    );
    patmos_kit::paint_text(
        ui,
        day,
        &state.day,
        m.strong(TextRole::Body),
        theme.text.primary,
        Align2::CENTER_CENTER,
    );

    // Horário: 09:00 | 18:00 | Outro, then what "Outro" holds.
    let at = line(ui, &tr.t("orders-time"));
    let other_label = tr.t("orders-time-other");
    let mut labels: Vec<&str> = state.times.iter().map(String::as_str).collect();
    labels.push(&other_label);
    let cells = labels.len();
    let seg = Rect::from_min_size(at.min, Vec2::new(m.px(CELL_W) * cells as f32, control));
    let mut seg_ui = place(ui, seg, "orders-times");
    let response = patmos_kit::segmented(
        &mut seg_ui,
        m,
        "orders-times",
        patmos_kit::Segmented {
            labels: &labels,
            selected: state.time.unwrap_or(state.times.len()),
            enabled: true,
            width: CELL_W * cells as f32,
        },
    );
    for index in 0..cells {
        let cell = Rect::from_min_size(
            Pos2::new(seg.left() + index as f32 * m.px(CELL_W), seg.top()),
            Vec2::new(m.px(CELL_W), control),
        );
        controls.push((
            if index < state.times.len() {
                Control::Time(index)
            } else {
                Control::Other
            },
            cell,
        ));
    }
    if let Some(patmos_kit::SegmentIntent::Select(index)) = response.intent {
        intents.push(match state.times.get(index) {
            Some(time) => Intent::Time(time.clone()),
            None => Intent::Other(state.other.clone()),
        });
    }
    let other = Rect::from_min_size(
        Pos2::new(seg.right() + gap, at.top()),
        Vec2::new(m.px(OTHER_W), control),
    );
    let mut text = state.other.clone();
    let mut other_ui = place(ui, other, "orders-other");
    let edited = patmos_kit::text_input(
        &mut other_ui,
        m,
        "orders-other",
        TextInput {
            text: &mut text,
            hint: "HH:MM",
            enabled: true,
            on: state.time.is_none(),
            width: OTHER_W,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: state.time.is_none() && state.other_bad,
        },
    );
    if edited.intent == Some(patmos_kit::TextIntent::Changed) {
        intents.push(Intent::Other(text));
    }

    // Nome
    let at = line(ui, &tr.t("setup-name"));
    let name = Rect::from_min_size(at.min, Vec2::new(m.px(NAME_W).min(at.width()), control));
    let mut text = state.name.clone();
    let mut name_ui = place(ui, name, "orders-name");
    let edited = patmos_kit::text_input(
        &mut name_ui,
        m,
        "orders-name",
        TextInput {
            text: &mut text,
            hint: "",
            enabled: true,
            on: false,
            width: name.width() / m.scale,
            password: false,
            number: false,
            focus: state.focus_name,
            select_all: state.focus_name,
            invalid: state.name.trim().is_empty(),
        },
    );
    controls.push((Control::Name, name));
    if edited.intent == Some(patmos_kit::TextIntent::Changed) {
        intents.push(Intent::Name(text));
    }
}

/// The hint on the left, "Criar roteiro ↵" on the right.
fn foot(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &OrdersIn,
    out: &mut Out<Intent>,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let pad = m.space(space::LG);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    let control = m.px(size::CONTROL);
    let main = Rect::from_min_size(
        Pos2::new(
            inner.right() - m.px(MAIN_W),
            rect.center().y - control / 2.0,
        ),
        Vec2::new(m.px(MAIN_W), control),
    );
    let cancel = main.translate(Vec2::new(-m.px(MAIN_W) - m.space(space::SM), 0.0));
    let note = Rect::from_min_max(
        inner.min,
        Pos2::new((main.left() - pad).max(inner.left()), inner.bottom()),
    );
    // The hint speaks of a new run order.
    if state.editing.is_none() {
        let font = m.font(TextRole::Small);
        let line = patmos_kit::ellipsize(ui, &tr.t("orders-hint"), font.clone(), note.width());
        patmos_kit::paint_text(
            ui,
            note,
            &line,
            font,
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
    }
    let editing = state.editing.is_some();
    if editing {
        let mut at = place(ui, cancel, "orders-cancel");
        if Button::new(&tr.t("setup-cancel"))
            .purpose(Purpose::Plain)
            .width(Width::Fixed(MAIN_W))
            .show(&mut at, m, "orders-cancel")
            .intent
            .is_some()
        {
            out.intents.push(Intent::CancelRun);
        }
        out.controls.push((Control::Cancel, cancel));
    }
    let (label, intent) = if editing {
        ("setup-save-run", Intent::SaveRun)
    } else {
        ("setup-create", Intent::Create)
    };
    let mut at = place(ui, main, "orders-create");
    if Button::new(&tr.t(label))
        .variant(Variant::Default)
        .key("↵")
        .enabled(state.ready)
        .width(Width::Fixed(MAIN_W))
        .show(&mut at, m, "orders-create")
        .intent
        .is_some()
    {
        out.intents.push(intent);
    }
    out.controls.push((Control::Create, main));
}
