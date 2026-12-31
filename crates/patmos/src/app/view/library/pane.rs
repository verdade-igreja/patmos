//! The side panel of the library: everything about the chosen item and everything to do with it
//! (ticket 16-03). Anúncios keeps its list and editor.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Vec2};
use patmos_kit::{
    self, Button, Metrics, TextRole, ThemeExt, Variant, Width, place, radius, size, space,
};

use super::super::run_order::Library;
use super::{Control, Intent, Out, PLAIN_KEY, Row, State, choose_reason, song_detail, wall};
use crate::i18n::Tr;

const PANE_W: f32 = 400.0;
const PANE_SMALL_W: f32 = 264.0;
/// Under this width of the page, at scale 1, the panel is the small one.
const WIDE: f32 = 1000.0;

/// The width the panel takes of `width`.
pub(super) fn width(width: f32, m: Metrics) -> f32 {
    m.px(if width / m.scale < WIDE {
        PANE_SMALL_W
    } else {
        PANE_W
    })
}

pub(super) fn pane(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(m.radius(radius::LG)),
        theme.surface.panel,
    );
    let inner = rect.shrink(m.space(space::MD));
    let control = m.px(size::CONTROL);
    let gap = m.space(space::SM);

    // The actions stand at the foot: "Mostrar agora" over "Adicionar em …" and its sections.
    let row = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - control), inner.max);
    let caret = Rect::from_min_max(Pos2::new(row.right() - control, row.top()), row.max);
    let main = Rect::from_min_max(row.min, Pos2::new(caret.left() - gap * 0.5, row.bottom()));
    let plain = row.translate(Vec2::new(0.0, -(control + gap)));
    plain_button(ui, plain, m, tr, state, out);
    add_button(ui, main, m, tr, state, out);
    super::target_menu(ui, caret, m, tr, state, out);

    // An image or a video can also stand behind the run order.
    let mut top = plain.top();
    if state.marked == 1
        && let Some(key) = chosen_media(state)
    {
        let at = plain.translate(Vec2::new(0.0, -(control + gap)));
        background_button(ui, at, m, tr, key, state, out);
        top = at.top();
    }

    let content = Rect::from_min_max(inner.min, Pos2::new(inner.right(), top - gap));
    if content.height() <= 0.0 {
        return;
    }
    if state.marked > 1 {
        let count = ("count", state.marked.to_string());
        line(ui, content, m, &tr.t_args("lib-chosen-n", &[count]));
    } else if let Some(preview) = &state.preview {
        let mut child = place(ui, content, "library-pane-song");
        child.set_clip_rect(content.intersect(ui.clip_rect()));
        let shown = song_detail::body(&mut child, content, m, tr, preview);
        out.intents
            .extend(shown.intents.into_iter().map(Intent::Preview));
    } else if let Some(index) = state.chosen.filter(|index| *index < state.rows.len()) {
        state.rows.row(index, &mut |row| item(ui, content, m, row));
    } else {
        line(ui, content, m, &tr.t("lib-pick-item"));
    }
}

/// The id of the chosen item when it is an image or a video.
fn chosen_media(state: &State<'_>) -> Option<i64> {
    let index = state.chosen.filter(|index| *index < state.rows.len())?;
    let mut media = None;
    state.rows.row(index, &mut |row| {
        let kind = if state.kind == Library::All {
            row.kind
        } else {
            state.kind
        };
        // In "Tudo" the row's key carries its kind; the file's own id is what is asked for.
        media = (kind == Library::Media).then_some(row.key);
    });
    media
}

fn background_button(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    key: i64,
    state: &State<'_>,
    out: &mut Out,
) {
    let label = tr.t("lib-pane-background");
    let mut at = place(ui, rect, "library-background");
    if Button::new(&label)
        .variant(Variant::Outline)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut at, m, "library-background")
        .intent
        .is_some()
    {
        let asked = Intent::UseAsBackground(key);
        out.intents.push(if state.kind == Library::All {
            wall::of(Library::Media, asked)
        } else {
            asked
        });
    }
    out.controls.push((Control::UseBackground, rect));
}

/// One muted line in the middle.
fn line(ui: &mut egui::Ui, rect: Rect, m: Metrics, text: &str) {
    let font = m.font(TextRole::Body);
    let shown = patmos_kit::ellipsize(ui, text, font.clone(), rect.width());
    let ink = ui.theme().text.muted;
    patmos_kit::paint_text(ui, rect, &shown, font, ink, Align2::CENTER_CENTER);
}

/// The picture of the chosen item, its name and one line.
fn item(ui: &mut egui::Ui, rect: Rect, m: Metrics, row: &Row<'_>) {
    let theme = ui.theme();
    let h = (rect.width() * 9.0 / 16.0).min(rect.height());
    let picture = Rect::from_min_size(rect.min, Vec2::new(rect.width(), h));
    wall::paint_picture(ui, picture, m, row);
    let name = Rect::from_min_size(
        Pos2::new(rect.left(), picture.bottom() + m.space(space::MD)),
        Vec2::new(rect.width(), m.px(size::CONTROL)),
    );
    if name.bottom() > rect.bottom() {
        return;
    }
    let font = m.strong(TextRole::Title);
    let shown = patmos_kit::ellipsize(ui, row.title, font.clone(), name.width());
    patmos_kit::paint_text(
        ui,
        name,
        &shown,
        font,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let under = Rect::from_min_size(
        Pos2::new(rect.left(), name.bottom()),
        Vec2::new(rect.width(), m.px(size::HELP_H)),
    );
    if under.bottom() <= rect.bottom() && !row.detail.is_empty() {
        let font = m.font(TextRole::Small);
        let shown = patmos_kit::ellipsize(ui, row.detail, font.clone(), under.width());
        patmos_kit::paint_text(
            ui,
            under,
            &shown,
            font,
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
    }
}

fn plain_button(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let label = tr.t("lib-show-now");
    let kind = if state.kind == Library::All {
        state
            .chosen
            .filter(|index| *index < state.rows.len())
            .map_or(Library::All, |index| {
                let mut kind = Library::All;
                state.rows.row(index, &mut |row| kind = row.kind);
                kind
            })
    } else {
        state.kind
    };
    let why = tr.t(choose_reason(kind));
    let mut at = place(ui, rect, "library-plain");
    if Button::new(&label)
        .why(&why)
        .key(PLAIN_KEY)
        .enabled(state.plain)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut at, m, "library-plain")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Plain);
    }
    out.controls.push((Control::Plain, rect));
}

fn add_button(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let label = super::add_label(tr, state);
    let why = tr.t(if state.locked {
        "run-locked"
    } else {
        choose_reason(state.kind)
    });
    let mut at = place(ui, rect, "library-add");
    if Button::new(&label)
        .why(&why)
        .variant(Variant::Default)
        .key("↵")
        .enabled(state.marked > 0 && !state.locked)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut at, m, "library-add")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Add);
    }
    out.controls.push((Control::Add, rect));
}
