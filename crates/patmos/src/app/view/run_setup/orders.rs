//! The "Roteiros" page: the run orders on the left, "Novo roteiro" on the right, "Criar
//! roteiro" in the foot.
//!
//! Every rectangle comes from the page's size alone: the cards, the fields and the foot keep
//! their place whatever is chosen. Only colours and texts change.

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, Vec2};
use patmos_kit::{
    self, Button, Icon, IconButton, Metrics, TextInput, TextRole, ThemeExt, TooltipExt, Variant,
    Width, place, size, space,
};

use super::super::page::Parts;
use super::super::purpose::{Purpose, PurposeExt};
use super::{
    Confirm, Control, EmetIntent, EmetLine, EmetRow, Intent, OrdersIn, Out, RunEntry, Start,
};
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
const COMPARE_MENU_W: f32 = 320.0;
const COMPARE_W: f32 = 160.0;
/// The part of the next service that shows at the end of the row.
const PEEK: f32 = 0.25;
/// The progress bar under the foot's line.
const THIN: f32 = 3.0;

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
    let (_, main, ready) = main_button(state);
    let enter = ready
        && !ui.ctx().any_popup_open()
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
    if enter {
        out.intents.push(main);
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
    patmos_kit::name_button(&response, format!("{} {}", run.name, run.when));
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

/// The service chosen in "Do Emet", when the form is making a run order.
fn chosen_service(state: &OrdersIn) -> Option<(&EmetRow, usize)> {
    let emet = state.emet.as_ref().filter(|_| state.editing.is_none())?;
    emet.chosen
        .filter(|index| *index < emet.cards.len())
        .map(|index| (emet, index))
}

/// The blue button of the foot: its label, what it asks and whether it can be pressed.
fn main_button(state: &OrdersIn) -> (&'static str, Intent, bool) {
    if let Some((emet, index)) = chosen_service(state) {
        let can = !emet.busy && emet.offline.is_none();
        let (label, intent) = if emet.plan.is_some() {
            ("emet-update-now", EmetIntent::Apply)
        } else if emet.cards[index].brought {
            ("emet-update", EmetIntent::Update)
        } else {
            ("setup-create", EmetIntent::Create)
        };
        return (label, Intent::Emet(intent), can);
    }
    if state.editing.is_some() {
        ("setup-save-run", Intent::SaveRun, state.ready)
    } else {
        ("setup-create", Intent::Create, state.ready)
    }
}

/// A line of small clickable text whose right end is `right`. Returns its rectangle.
fn link(
    ui: &mut egui::Ui,
    m: Metrics,
    (right, top, height): (f32, f32, f32),
    id: &str,
    label: &str,
    enabled: bool,
) -> (Rect, bool) {
    let font = m.font(TextRole::Small);
    let wide = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), ui.theme().accent.base)
        .size()
        .x;
    let rect = Rect::from_min_size(Pos2::new(right - wide, top), Vec2::new(wide, height));
    let response = ui.interact(
        rect,
        ui.scope_id().with(id),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let theme = ui.theme();
    let ink = match (enabled, response.hovered()) {
        (false, _) => theme.text.muted,
        (true, true) => theme.accent.light,
        (true, false) => theme.accent.base,
    };
    if response.has_focus() {
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            Stroke::new(1.0, theme.accent.base),
        );
    }
    patmos_kit::paint_text(ui, rect, label, font, ink, Align2::LEFT_CENTER);
    let clicked = enabled && response.clicked();
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    (rect, clicked)
}

/// "Novo roteiro": the start cards, "Do Emet", then Dia, Horário and Nome.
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
        // "Editar modelos…" sits at the end of the heading's line.
        let top = ui.cursor().top();
        let left = ui.cursor().left();
        patmos_kit::section_header(ui, m, "orders-new", &tr.t("orders-new"));
        let line = (left + width, top, ui.cursor().top() - top);
        let label = tr.t("orders-edit-templates");
        let (at, clicked) = link(ui, m, line, "orders-edit-templates", &label, true);
        if clicked {
            intents.push(Intent::EditTemplates);
        }
        controls.push((Control::EditTemplates, at));
        cards(ui, width, m, tr, state, &mut intents, &mut controls);
        if let Some(emet) = &state.emet {
            ui.add_space(m.space(space::MD));
            services(ui, width, m, tr, emet, &mut intents, &mut controls);
        }
        ui.add_space(m.space(space::LG));
        match state.emet.as_ref().and_then(|emet| emet.plan.as_ref()) {
            Some(plan) => changes(ui, width, m, tr, plan),
            None => fields(ui, width, m, tr, state, &mut intents, &mut controls),
        }
    });
    out.intents.extend(intents);
    out.controls.extend(controls);
}

/// "Do Emet": a heading with the reason when offline, and the services in one row that scrolls
/// sideways.
fn services(
    ui: &mut egui::Ui,
    width: f32,
    m: Metrics,
    tr: &Tr,
    emet: &EmetRow,
    intents: &mut Vec<Intent>,
    controls: &mut Vec<(Control, Rect)>,
) {
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    patmos_kit::section_header(ui, m, "orders-emet", &tr.t("emet-row"));
    let height = ui.cursor().top() - top;
    let offline = emet.offline.is_some();
    let (label, intent) = if offline {
        ("emet-row-retry", EmetIntent::Retry)
    } else {
        ("emet-row-lyrics", EmetIntent::Lyrics)
    };
    let label = tr.t(label);
    let line = (left + width, top, height);
    let (at, clicked) = link(ui, m, line, "orders-emet-link", &label, !emet.busy);
    if clicked {
        intents.push(Intent::Emet(intent));
    }
    controls.push((Control::EmetLink, at));
    if let Some(reason) = &emet.offline {
        let heading = tr.t("emet-row");
        let used = ui
            .painter()
            .layout_no_wrap(heading, m.strong(TextRole::Body), ui.theme().text.muted)
            .size()
            .x;
        let room = Rect::from_min_max(
            Pos2::new(left + used + m.space(space::XL), top),
            Pos2::new(at.left() - m.space(space::MD), top + height),
        );
        if room.width() > 0.0 {
            let font = m.font(TextRole::Small);
            let shown = patmos_kit::ellipsize(ui, reason, font.clone(), room.width());
            patmos_kit::paint_text(
                ui,
                room,
                &shown,
                font,
                ui.theme().tones.danger.fill,
                Align2::LEFT_CENTER,
            );
        }
    }
    let (area, _) = ui.allocate_exact_size(Vec2::new(width, m.px(CARD_H)), Sense::hover());
    if emet.cards.is_empty() {
        let text = tr.t(if emet.loading {
            "emet-row-loading"
        } else {
            "emet-none"
        });
        patmos_kit::paint_text(
            ui,
            area,
            &text,
            m.font(TextRole::Small),
            ui.theme().text.muted,
            Align2::LEFT_CENTER,
        );
        return;
    }
    let gap = m.space(space::SM);
    let across = across(width, m);
    // With more services than fit, a part of the next one shows that the row goes on.
    let card_w = if emet.cards.len() > across {
        (width - gap * across as f32) / (across as f32 + PEEK)
    } else {
        (width - gap * (across - 1) as f32) / across as f32
    };
    let enabled = !offline && !emet.busy;
    let mut child = place(ui, area, "orders-services");
    egui::ScrollArea::horizontal()
        .id_salt("orders-services-scroll")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let count = emet.cards.len() as f32;
            let (row, _) = ui.allocate_exact_size(
                Vec2::new(count * (card_w + gap) - gap, m.px(CARD_H)),
                Sense::hover(),
            );
            for (index, service) in emet.cards.iter().enumerate() {
                let rect = Rect::from_min_size(
                    Pos2::new(row.left() + index as f32 * (card_w + gap), row.top()),
                    Vec2::new(card_w, m.px(CARD_H)),
                );
                controls.push((Control::Service(index), rect));
                let detail = if service.brought {
                    tr.t_args("emet-card-brought", &[("when", service.when.clone())])
                } else {
                    service.when.clone()
                };
                let clicked = card(
                    ui,
                    rect,
                    m,
                    ("orders-service", index),
                    (&service.name, &detail),
                    // The card being downloaded stays marked.
                    emet.chosen == Some(index) && !offline,
                    enabled,
                );
                if clicked {
                    intents.push(Intent::Emet(EmetIntent::Pick(index)));
                }
            }
        });
}

/// What "Atualizar" will change, in the place of the fields.
fn changes(ui: &mut egui::Ui, width: f32, m: Metrics, tr: &Tr, plan: &[String]) {
    patmos_kit::section_header(ui, m, "orders-changes", &tr.t("emet-plan-title"));
    for line in plan {
        let galley = ui.painter().layout(
            line.clone(),
            m.font(TextRole::Body),
            ui.theme().text.soft,
            width,
        );
        let (at, _) = ui.allocate_exact_size(Vec2::new(width, galley.size().y), Sense::hover());
        ui.painter().galley(at.min, galley, ui.theme().text.soft);
        ui.add_space(m.space(space::SM));
    }
}

fn across(width: f32, m: Metrics) -> usize {
    let gap = m.space(space::SM);
    ((width + gap) / (m.px(CARD_MIN_W) + gap))
        .floor()
        .clamp(1.0, CARD_MAX_ACROSS as f32) as usize
}

/// One start card. Returns whether it was clicked.
fn card(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    id: (&str, usize),
    (title, detail): (&str, &str),
    chosen: bool,
    enabled: bool,
) -> bool {
    let response = ui.interact(
        rect,
        ui.scope_id().with(id),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, chosen, title));
    let theme = ui.theme();
    let hover = enabled && response.hovered();
    let (fill, border, text) = if chosen {
        (theme.accent.bg, theme.accent.base, theme.text.primary)
    } else if hover || response.has_focus() {
        (
            theme.surface.hover,
            theme.border.control,
            theme.text.primary,
        )
    } else if enabled {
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
    two_lines(ui, inner, m, title, detail, text);
    enabled && response.clicked()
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
    let across = across(width, m);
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
        // A chosen service takes the place of the chosen card.
        let chosen = start == Some(state.start) && chosen_service(state).is_none();
        let clicked = card(
            ui,
            rect,
            m,
            ("orders-card", index),
            (&title, &detail),
            chosen,
            start.is_some(),
        );
        if let Some(start) = start
            && clicked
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
    // A service of Emet brings its own day, time and name.
    let own = chosen_service(state).is_none();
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
            .enabled(own)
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
            enabled: own,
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
            enabled: own,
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
    let edited = patmos_kit::captioned(&mut name_ui, &tr.t("setup-name"), |at| {
        patmos_kit::text_input(
            at,
            m,
            "orders-name",
            TextInput {
                text: &mut text,
                hint: "",
                enabled: own,
                on: false,
                width: name.width() / m.scale,
                password: false,
                number: false,
                focus: state.focus_name,
                select_all: state.focus_name,
                invalid: state.name.trim().is_empty(),
            },
        )
    });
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
    let compare_at = Rect::from_min_size(
        Pos2::new(
            main.left() - m.space(space::SM) - m.px(COMPARE_W),
            main.top(),
        ),
        Vec2::new(m.px(COMPARE_W), control),
    );
    let note = Rect::from_min_max(
        inner.min,
        Pos2::new((main.left() - pad).max(inner.left()), inner.bottom()),
    );
    let emet = state.emet.as_ref().filter(|_| state.editing.is_none());
    // The hint speaks of a new run order; a download or its report takes its place.
    if state.editing.is_none() {
        let compare = emet.is_some_and(|emet| !emet.compare.is_empty() && emet.plan.is_none());
        let mut note = note;
        if compare {
            note.max.x = (compare_at.left() - pad).max(note.left());
        } else if emet.is_some_and(|emet| emet.plan.is_some()) {
            note.max.x = (cancel.left() - pad).max(note.left());
        }
        status(ui, note, m, tr, state);
    }
    if let Some(emet) = emet {
        if emet.plan.is_some() {
            let mut at = place(ui, cancel, "orders-cancel");
            if Button::new(&tr.t("setup-cancel"))
                .purpose(Purpose::Plain)
                .width(Width::Fixed(MAIN_W))
                .show(&mut at, m, "orders-cancel")
                .intent
                .is_some()
            {
                out.intents.push(Intent::Emet(EmetIntent::Cancel));
            }
            out.controls.push((Control::Cancel, cancel));
        } else if !emet.compare.is_empty() {
            compare_button(ui, compare_at, m, tr, &emet.compare, out);
        }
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
    let (label, intent, ready) = main_button(state);
    let mut at = place(ui, main, "orders-create");
    if Button::new(&tr.t(label))
        .variant(Variant::Default)
        .key("↵")
        .enabled(ready)
        .width(Width::Fixed(MAIN_W))
        .show(&mut at, m, "orders-create")
        .intent
        .is_some()
    {
        out.intents.push(intent);
    }
    out.controls.push((Control::Create, main));
}

/// "Comparar letras": one song compares at once, more are listed in a menu.
fn compare_button(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    songs: &[String],
    out: &mut Out<Intent>,
) {
    let mut at = place(ui, rect, "orders-compare");
    let response = Button::new(&tr.t("emet-compare"))
        .variant(Variant::Secondary)
        .width(Width::Fixed(COMPARE_W))
        .show(&mut at, m, "orders-compare");
    out.controls.push((Control::Compare, rect));
    let id = egui::Id::unique("orders-compare-menu");
    if response.intent.is_some() {
        if songs.len() == 1 {
            out.intents.push(Intent::Emet(EmetIntent::Compare(0)));
            return;
        }
        egui::Popup::toggle_id(ui.ctx(), id);
    }
    if !egui::Popup::is_id_open(ui.ctx(), id) {
        return;
    }
    let popup = egui::Popup::new(id, ui.ctx().clone(), rect, ui.layer_id())
        .align(egui::RectAlign::TOP_END)
        .open_memory(None);
    let theme = ui.theme();
    patmos_kit::Menu::new(COMPARE_MENU_W).show(popup, m, &theme, |menu| {
        for (index, song) in songs.iter().enumerate() {
            if menu.item(song).show().intent.is_some() {
                out.intents.push(Intent::Emet(EmetIntent::Compare(index)));
                menu.close();
            }
        }
    });
}

/// The foot's left side: what a download of Emet does or did, else what the button will do.
/// Three lines at most; the whole text is under the pointer.
fn status(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &OrdersIn) {
    if rect.width() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    let line = state
        .emet
        .as_ref()
        .map_or(&EmetLine::None, |emet| &emet.line);
    let (text, color) = match line {
        EmetLine::Working(text, _) | EmetLine::Done(text) => (text.clone(), theme.text.soft),
        EmetLine::Failed(text) => (text.clone(), theme.tones.danger.fill),
        EmetLine::None | EmetLine::Quiet(_) => {
            let hint = if chosen_service(state).is_some() {
                "emet-card-hint"
            } else {
                "orders-hint"
            };
            (tr.t(hint), theme.text.muted)
        }
    };
    let mut job =
        egui::text::LayoutJob::simple(text.clone(), m.font(TextRole::Small), color, rect.width());
    job.wrap.max_rows = 3;
    let galley = ui.painter().layout_job(job);
    let cut = galley.elided;
    let at = Pos2::new(rect.left(), rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(at, galley, color);
    if let EmetLine::Working(_, done) = line {
        let track = Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - m.px(THIN) - m.space(space::XS)),
            Vec2::new(rect.width(), m.px(THIN)),
        );
        ui.painter()
            .rect_filled(track, m.radius(2), theme.border.control);
        let filled = Rect::from_min_size(
            track.min,
            Vec2::new(track.width() * done.clamp(0.0, 1.0), track.height()),
        );
        ui.painter()
            .rect_filled(filled, m.radius(2), theme.accent.base);
    }
    if cut {
        ui.interact(rect, ui.scope_id().with("orders-status"), Sense::hover())
            .tooltip(&text);
    }
}
