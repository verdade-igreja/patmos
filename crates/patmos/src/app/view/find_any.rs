//! The search of everything (Ctrl/Cmd+K): a sheet over the middle column with one field, the
//! things found in one list, and what the keys do. Programa and the command keys stay in sight.
//!
//! The sheet is always as tall as [`ROWS`] rows, so nothing moves while typing. The keys are
//! read by the application before anything draws (`app/find_any.rs`).

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};
use patmos_kit::{
    Button, Icon, Metrics, TextInput, TextIntent, TextRole, ThemeExt, Variant, Width, place,
    radius, size, space,
};

use crate::i18n::Tr;

const WIDTH: f32 = 688.0;
const ROW_H: f32 = 40.0;
/// Rows in sight; more scroll.
const ROWS: f32 = 8.0;
const KIND_W: f32 = 104.0;
const OPEN_W: f32 = 128.0;
const ADD_W: f32 = 212.0;
const SHOW_W: f32 = 196.0;
const CLOSE_W: f32 = 104.0;
const ADD_KEY: &str = if cfg!(target_os = "macos") {
    "⌘↵"
} else {
    "Ctrl ↵"
};

const SHOW_KEY: &str = "Shift ↵";

/// One thing found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub icon: Icon,
    pub name: String,
    /// What is under the name: the artist, the line of the lyrics, the date.
    pub note: String,
    /// "Música", "Slides", "Página".
    pub kind: String,
}

pub(crate) struct State<'a> {
    pub text: &'a str,
    pub rows: &'a [Row],
    pub chosen: usize,
    /// Nothing was typed: the rows are what was opened last.
    pub recent: bool,
    /// The chosen row can go to the run order now.
    pub can_add: bool,
    /// Enter uses the chosen row on the projection now, instead of opening it.
    pub uses: bool,
    /// The chosen row is a file the library can show.
    pub can_show: bool,
    /// Scroll to the chosen row.
    pub reveal: bool,
    /// Select the text, so typing replaces it.
    pub select: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Text(String),
    Open(usize),
    Add,
    /// Shows the chosen file in the library.
    Show,
    Close,
}

/// The sheet inside the middle column.
fn sheet(centre: Rect, m: Metrics) -> Rect {
    let side = m.space(space::XXL);
    let pad = m.space(space::MD);
    let width = m.px(WIDTH).min(centre.width() - side * 2.0).max(0.0);
    let height =
        pad * 3.0 + m.px(size::ROW) + m.px(size::CONTROL_SM) + m.px(ROW_H) * ROWS + m.px(size::ROW);
    let top = centre.top() + side.min((centre.height() - height).max(0.0) * 0.5);
    Rect::from_min_size(
        Pos2::new(centre.center().x - width * 0.5, top),
        Vec2::new(width, height.min(centre.bottom() - top)),
    )
}

pub(super) fn show(
    ctx: &egui::Context,
    centre: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let outside = egui::Area::new(egui::Id::unique("find-any-behind"))
        .order(egui::Order::Foreground)
        .fixed_pos(centre.min)
        .constrain(false)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(centre.size(), Sense::click());
            patmos_kit::not_a_control(&response);
            ui.painter()
                .rect_filled(rect, 0.0, ui.theme().surface.scrim_soft);
            response.clicked()
        })
        .inner;
    if outside {
        intents.push(Intent::Close);
    }
    let rect = sheet(centre, m);
    let area = egui::Area::new(egui::Id::unique("find-any"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            patmos_kit::not_a_control(&ui.allocate_rect(rect, Sense::click_and_drag()));
            paint(ui, rect, m, tr, state, &mut intents);
        });
    ctx.move_to_top(area.response.layer_id);
    intents
}

fn paint(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) {
    let theme = ui.theme();
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(m.radius(radius::LG)),
        theme.surface.panel,
        egui::Stroke::new(1.0, theme.border.control),
        egui::StrokeKind::Inside,
    );
    let foot = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - m.px(size::ROW)),
        rect.max,
    );
    let mut cut = patmos_kit::Cut::new(Rect::from_min_max(
        rect.min + Vec2::splat(m.space(space::MD)),
        Pos2::new(rect.right() - m.space(space::MD), foot.top()),
    ));
    field(ui, cut.top(m.px(size::ROW)), m, tr, state, intents);
    let _ = cut.top(m.space(space::SM));
    let head = cut.top(m.px(size::CONTROL_SM));
    let title = tr.t(if state.recent {
        "find-any-recent"
    } else if state.rows.is_empty() {
        "find-any-none"
    } else {
        "find-any-found"
    });
    patmos_kit::paint_text(
        ui,
        head,
        &title,
        m.strong(TextRole::Caption),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    list(ui, cut.rest(), m, state, intents);
    keys(ui, foot, m, tr, state, intents);
}

fn field(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) {
    // The keyboard comes here before the field reads it: a page under the sheet may ask for the
    // focus in every frame.
    let known = egui::Id::unique("find-any-field");
    if let Some(id) = ui.ctx().data(|data| data.get_temp::<egui::Id>(known)) {
        ui.memory_mut(|memory| memory.request_focus(id));
    }
    let mut text = state.text.to_owned();
    let hint = tr.t("find-any-hint");
    let mut child = place(ui, rect, "find-any-field");
    let (response, edit) = patmos_kit::edit_raw(
        &mut child,
        m,
        rect,
        TextInput {
            text: &mut text,
            hint: &hint,
            enabled: true,
            on: false,
            width: rect.width() / m.scale,
            password: false,
            number: false,
            focus: true,
            select_all: state.select,
            invalid: false,
        },
    );
    ui.ctx().data_mut(|data| data.insert_temp(known, edit.id));
    if response.intent == Some(TextIntent::Changed) {
        intents.push(Intent::Text(text));
    }
}

fn list(ui: &mut egui::Ui, rect: Rect, m: Metrics, state: &State<'_>, intents: &mut Vec<Intent>) {
    if rect.height() <= 0.0 {
        return;
    }
    let mut child = place(ui, rect, "find-any-list");
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    patmos_kit::scroll_y(&mut child, "find-any-scroll", |ui| {
        let row_h = m.px(ROW_H);
        let (content, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), row_h * state.rows.len() as f32),
            Sense::hover(),
        );
        for (index, row) in state.rows.iter().enumerate() {
            let at = Rect::from_min_size(
                content.min + Vec2::new(0.0, index as f32 * row_h),
                Vec2::new(content.width(), row_h),
            );
            let on = index == state.chosen;
            if on && state.reveal {
                ui.scroll_to_rect(at, None);
            }
            if paint_row(ui, at, m, index, row, on) {
                intents.push(Intent::Open(index));
            }
        }
    });
}

fn paint_row(ui: &egui::Ui, rect: Rect, m: Metrics, index: usize, row: &Row, on: bool) -> bool {
    let theme = ui.theme();
    let response = ui
        .interact(
            rect,
            ui.scope_id().with(("find-any-row", index)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let label = format!("{} · {}", row.name, row.kind);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label.clone()));
    let shape = rect.shrink2(Vec2::new(0.0, 1.0));
    let corner = egui::CornerRadius::same(m.radius(radius::MD));
    if on {
        ui.painter().rect(
            shape,
            corner,
            theme.accent.bg,
            egui::Stroke::new(1.0, theme.accent.base),
            egui::StrokeKind::Inside,
        );
    } else {
        let hover = ui
            .ctx()
            .animate_bool(response.id.with("hover"), response.hovered());
        ui.painter().rect_filled(
            shape,
            corner,
            egui::Color32::TRANSPARENT.lerp_to_gamma(theme.surface.hover, hover),
        );
    }
    let pad = m.space(space::MD);
    let icon = Rect::from_center_size(
        Pos2::new(rect.left() + pad + m.px(size::ICON) * 0.5, rect.center().y),
        Vec2::splat(m.px(size::ICON)),
    );
    patmos_kit::paint_icon(ui, icon, row.icon, m, theme.text.soft);
    let kind = Rect::from_min_max(
        Pos2::new(rect.right() - pad - m.px(KIND_W), rect.top()),
        Pos2::new(rect.right() - pad, rect.bottom()),
    );
    let small = m.font(TextRole::Small);
    patmos_kit::paint_text(
        ui,
        kind,
        &row.kind,
        small.clone(),
        theme.text.muted,
        Align2::RIGHT_CENTER,
    );
    let words = Rect::from_min_max(
        Pos2::new(icon.right() + pad, shape.top()),
        Pos2::new((kind.left() - pad).max(icon.right() + pad), shape.bottom()),
    );
    let half = words.height() * 0.5;
    let line = |top: f32| {
        Rect::from_min_size(Pos2::new(words.left(), top), Vec2::new(words.width(), half))
    };
    let strong = m.strong(TextRole::Body);
    let name = patmos_kit::ellipsize(ui, &row.name, strong.clone(), words.width());
    let name_at = if row.note.is_empty() {
        words
    } else {
        line(words.top())
    };
    patmos_kit::paint_text(
        ui,
        name_at,
        &name,
        strong,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let note = patmos_kit::ellipsize(ui, &row.note, small.clone(), words.width());
    patmos_kit::paint_text(
        ui,
        line(words.top() + half),
        &note,
        small,
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    response.clicked()
}

/// What the keys do, as buttons.
fn keys(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    intents: &mut Vec<Intent>,
) {
    ui.painter().hline(
        rect.x_range(),
        rect.top(),
        egui::Stroke::new(1.0, ui.theme().border.subtle),
    );
    let any = !state.rows.is_empty();
    let pad = m.space(space::MD);
    let y = rect.center().y - m.px(size::CONTROL) * 0.5;
    let mut left = rect.left() + pad;
    for (width, word, key, enabled, intent) in [
        (
            OPEN_W,
            if state.uses {
                "find-any-use"
            } else {
                "find-any-open"
            },
            "↵",
            any,
            Intent::Open(state.chosen),
        ),
        (
            ADD_W,
            "find-any-add",
            ADD_KEY,
            any && state.can_add,
            Intent::Add,
        ),
        (
            SHOW_W,
            "find-any-show",
            SHOW_KEY,
            any && state.can_show,
            Intent::Show,
        ),
        (CLOSE_W, "find-any-close", "Esc", true, Intent::Close),
    ] {
        let at = Rect::from_min_size(
            Pos2::new(left, y),
            Vec2::new(m.px(width), m.px(size::CONTROL)),
        );
        left = at.right() + m.space(space::XS);
        let label = tr.t(word);
        let mut child = place(ui, at, word);
        let button = Button::new(&label).variant(Variant::Ghost);
        // Amber, as everything that reaches the projection.
        let button = button.warm(word == "find-any-use");
        if button
            .key_first(key)
            .enabled(enabled)
            .width(Width::Fixed(width))
            .show(&mut child, m, word)
            .intent
            .is_some()
        {
            intents.push(intent);
        }
    }
}
