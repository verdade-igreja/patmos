//! The announcements editor of the Biblioteca Anúncios tab: a 16:9 preview, the name, the
//! text, and the joined pick-ones for where, how and how long.
//!
//! The list, the tabs and the foot live on the library page. This module draws the editor
//! and the delete question. The view takes plain data ([`Edit`]) and returns [`Intent`]s.
//! It never reads the application. Name and text stay a draft until the field loses focus,
//! Enter, another announcement, another tab, or leaving the page.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, Vec2};
use patmos_core::announce::{
    AnnounceMotion, AnnouncePos, BAND_HEIGHT_FRACTION, DURATION_PRESETS_SECS, MAX_DURATION_SECS,
    MIN_DURATION_SECS,
};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{
    self, ChoiceGrid, Confirm, Field, Metrics, TextInput, TextRole, place, radius, size, space,
};

/// Preview width over height.
const PREVIEW_ASPECT: f32 = 16.0 / 9.0;
/// The wireframe caps the picture at this height, so a wide page stays a picture, not a wall.
const PREVIEW_MAX_H: f32 = 200.0;
/// Share of the motion-and-duration row taken by Fixo · Rolando.
const MOTION_SHARE: f32 = 0.4;
/// A hairline around the preview picture.
const HAIRLINE: f32 = 1.0;
/// Inset of the "Prévia" label from the preview corner.
const PREVIEW_LABEL_INSET: f32 = space::SM;

/// The chosen announcement, as the editor draws it.
pub(crate) struct Edit<'a> {
    pub chosen: bool,
    pub name: &'a str,
    pub text: &'a str,
    pub pos: AnnouncePos,
    pub motion: AnnounceMotion,
    /// `None`: until stopped. A value that is not 10, 30 or 60 paints no duration cell.
    pub secs: Option<u32>,
    /// This announcement is on air: the foot offers to take it off.
    pub on_air: bool,
    /// The text field takes the keyboard this frame.
    pub focus_text: bool,
    /// Output width divided by output height; the preview takes this shape.
    pub output_aspect: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Select(i64),
    New,
    /// "Cópia": another one with the same text.
    Copy,
    Delete,
    Name(String),
    Text(String),
    /// Writes the draft: blur, Enter, another announcement, another tab, leaving the page.
    Save,
    Pos(AnnouncePos),
    Motion(AnnounceMotion),
    Secs(Option<u32>),
    /// "Adicionar em <seção>": saves a draft first.
    Add,
}

/// A control the editor drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Preview,
    Name,
    Text,
    Pos(usize),
    Motion(usize),
    Secs(usize),
    Forever,
    /// The red button of the delete question.
    DeleteYes,
    DeleteNo,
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

/// "embaixo · fixo · 30 s", "no meio · fixo", "embaixo · rolando".
pub(crate) fn detail_line(
    tr: &Tr,
    pos: AnnouncePos,
    motion: AnnounceMotion,
    secs: Option<u32>,
) -> String {
    let where_id = match pos {
        AnnouncePos::Top => "an-where-top",
        AnnouncePos::Centre => "an-where-centre",
        AnnouncePos::Bottom => "an-where-bottom",
    };
    let how_id = match motion {
        AnnounceMotion::Still => "an-how-still",
        AnnounceMotion::Scrolling => "an-how-scroll",
    };
    let where_ = tr.t(where_id);
    let how = tr.t(how_id);
    match (motion, secs) {
        (AnnounceMotion::Still, Some(n)) => {
            let time = tr.t_args("an-secs-n", &[("n", n.to_string())]);
            format!("{where_} · {how} · {time}")
        }
        _ => format!("{where_} · {how}"),
    }
}

/// What a typed number of seconds means: a whole number from 1 to 3600, or nothing.
pub(crate) fn parse_secs(text: &str) -> Option<u32> {
    let n: u32 = text.trim().parse().ok()?;
    (MIN_DURATION_SECS..=MAX_DURATION_SECS)
        .contains(&n)
        .then_some(n)
}

/// Whether the "delete this announcement?" question is open. It lives in the context, so the
/// application keeps no state for it.
pub(crate) fn asking_delete(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(egui::Id::NULL.with("announce-delete-asked")))
        .unwrap_or(false)
}

pub(crate) fn set_asking_delete(ctx: &egui::Context, asking: bool) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::NULL.with("announce-delete-asked"), asking));
}

fn bare_field() -> Field<'static> {
    Field {
        no_help: true,
        ..Field::default()
    }
}

/// Draws the editor in `rect`. When nothing is chosen, a muted line and no form.
pub(super) fn editor(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, edit: &Edit<'_>) -> Out {
    let mut out = Out {
        intents: Vec::new(),
        controls: Vec::new(),
    };
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    if !edit.chosen {
        patmos_kit::paint_text(
            ui,
            rect,
            &tr.t("an-none"),
            m.font(TextRole::Body),
            ui.theme().text.muted,
            Align2::CENTER_CENTER,
        );
        return out;
    }
    let gap = m.space(space::SM);
    let field_h = m.px(bare_field().height(size::CONTROL));
    let control = m.px(size::CONTROL);
    let form = field_h + gap + field_h + gap + control + gap + control;
    let room = (rect.height() - form - gap).max(0.0);
    let cap = m.px(PREVIEW_MAX_H).min(room);
    let mut preview_w = rect.width();
    let mut preview_h = preview_w / PREVIEW_ASPECT;
    if cap > 0.0 && preview_h > cap {
        preview_h = cap;
        // A short page keeps 16:9. A tall page keeps the column width, as the wireframe does.
        if room < m.px(PREVIEW_MAX_H) {
            preview_w = (preview_h * PREVIEW_ASPECT).min(rect.width());
        }
    }
    let preview = Rect::from_min_size(
        Pos2::new(rect.left() + (rect.width() - preview_w) * 0.5, rect.top()),
        Vec2::new(preview_w, preview_h),
    );
    // The slot stays the same for every projector; the picture in it takes the output's shape.
    let picture = super::viewer::fit_aspect(preview, edit.output_aspect);
    paint_preview(ui, picture, m, tr, edit);
    out.controls.push((Control::Preview, preview));

    let mut y = preview.bottom() + gap;
    let name_rect =
        Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), field_h));
    y = name_rect.bottom() + gap;
    line_field(
        ui,
        name_rect,
        m,
        tr,
        "an-name",
        "",
        edit.name,
        Control::Name,
        Intent::Name,
        false,
        &mut out,
    );
    let text_rect =
        Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), field_h));
    y = text_rect.bottom() + gap;
    let hint = tr.t("an-text-ph");
    line_field(
        ui,
        text_rect,
        m,
        tr,
        "an-text",
        &hint,
        edit.text,
        Control::Text,
        Intent::Text,
        edit.focus_text,
        &mut out,
    );

    let pos_rect = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), control));
    y = pos_rect.bottom() + gap;
    let pos_labels: Vec<String> = POSITIONS.iter().map(|(_, id)| tr.t(id)).collect();
    let pos_refs: Vec<&str> = pos_labels.iter().map(String::as_str).collect();
    let pos_on = POSITIONS
        .iter()
        .position(|(pos, _)| *pos == edit.pos)
        .unwrap_or(0);
    pick(
        ui,
        pos_rect,
        m,
        "announce-pos",
        &pos_refs,
        Some(pos_on),
        Control::Pos,
        &mut out,
        |index| Intent::Pos(POSITIONS[index].0),
    );

    let row = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), control));
    let split = m.space(space::SM);
    let motion_w = ((row.width() - split) * MOTION_SHARE).max(0.0);
    let motion_rect = Rect::from_min_size(row.min, Vec2::new(motion_w, row.height()));
    let duration_rect = Rect::from_min_max(
        Pos2::new((motion_rect.right() + split).min(row.right()), row.top()),
        row.max,
    );
    let motion_labels: Vec<String> = MOTIONS.iter().map(|(_, id)| tr.t(id)).collect();
    let motion_refs: Vec<&str> = motion_labels.iter().map(String::as_str).collect();
    let motion_on = MOTIONS
        .iter()
        .position(|(motion, _)| *motion == edit.motion)
        .unwrap_or(0);
    pick(
        ui,
        motion_rect,
        m,
        "announce-motion",
        &motion_refs,
        Some(motion_on),
        Control::Motion,
        &mut out,
        |index| Intent::Motion(MOTIONS[index].0),
    );

    let mut duration_labels: Vec<String> = DURATION_PRESETS_SECS
        .iter()
        .map(|secs| tr.t_args("an-secs-n", &[("n", secs.to_string())]))
        .collect();
    duration_labels.push(tr.t("an-forever"));
    let duration_refs: Vec<&str> = duration_labels.iter().map(String::as_str).collect();
    let duration_on = match edit.secs {
        None => Some(DURATION_PRESETS_SECS.len()),
        Some(secs) => DURATION_PRESETS_SECS
            .iter()
            .position(|preset| *preset == secs),
    };
    pick(
        ui,
        duration_rect,
        m,
        "announce-duration",
        &duration_refs,
        duration_on,
        |index| {
            if index < DURATION_PRESETS_SECS.len() {
                Control::Secs(index)
            } else {
                Control::Forever
            }
        },
        &mut out,
        |index| {
            if index < DURATION_PRESETS_SECS.len() {
                Intent::Secs(Some(DURATION_PRESETS_SECS[index]))
            } else {
                Intent::Secs(None)
            }
        },
    );
    out
}

fn paint_preview(ui: &egui::Ui, rect: Rect, m: Metrics, tr: &Tr, edit: &Edit<'_>) {
    let theme = ui.theme();
    let corner = egui::CornerRadius::same(m.radius(radius::MD));
    ui.painter().rect_filled(rect, corner, theme.surface.panel);
    ui.painter().rect_stroke(
        rect,
        corner,
        Stroke::new(m.px(HAIRLINE), theme.border.subtle),
        egui::StrokeKind::Inside,
    );
    let band_h = (rect.height() * BAND_HEIGHT_FRACTION)
        .max(m.px(TextRole::Small.size()) + m.space(space::SM) * 2.0);
    let band_y = match edit.pos {
        AnnouncePos::Top => rect.top(),
        AnnouncePos::Centre => rect.center().y - band_h * 0.5,
        AnnouncePos::Bottom => rect.bottom() - band_h,
    };
    let band = Rect::from_min_size(
        Pos2::new(rect.left(), band_y),
        Vec2::new(rect.width(), band_h.min(rect.height())),
    )
    .intersect(rect);
    ui.painter().with_clip_rect(rect).rect_filled(
        band,
        egui::CornerRadius::ZERO,
        theme.surface.scrim_strong,
    );
    let shown = if edit.text.trim().is_empty() {
        tr.t("an-text-ph")
    } else {
        edit.text.to_owned()
    };
    let font = m.font(TextRole::Small);
    let line = patmos_kit::ellipsize(
        ui,
        &shown,
        font.clone(),
        (band.width() - m.space(space::MD) * 2.0).max(0.0),
    );
    let ink = if edit.text.trim().is_empty() {
        theme.text.muted
    } else {
        theme.text.primary
    };
    patmos_kit::paint_text(ui, band, &line, font, ink, Align2::CENTER_CENTER);
    let label = tr.t("an-preview");
    let inset = m.space(PREVIEW_LABEL_INSET);
    let label_box = Rect::from_min_size(
        Pos2::new(rect.left() + inset, rect.top() + inset),
        Vec2::new(
            (rect.width() - inset * 2.0).max(0.0),
            m.px(TextRole::Small.size()),
        ),
    );
    patmos_kit::paint_text(
        ui,
        label_box,
        &label,
        m.strong(TextRole::Small),
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
}

#[allow(clippy::too_many_arguments)]
fn line_field(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    caption_id: &str,
    hint: &str,
    value: &str,
    control: Control,
    intent: fn(String) -> Intent,
    focus: bool,
    out: &mut Out,
) {
    let mut text = value.to_owned();
    let caption = tr.t(caption_id);
    let mut child = place(ui, rect, ("announce-field", caption_id));
    let shown = Field {
        label: &caption,
        ..bare_field()
    }
    .show(
        &mut child,
        m,
        "field",
        rect.width() / m.scale,
        size::CONTROL,
        |ui, area, invalid| {
            patmos_kit::edit_in(
                ui,
                m,
                area,
                TextInput {
                    text: &mut text,
                    hint,
                    enabled: true,
                    on: false,
                    width: area.width() / m.scale,
                    password: false,
                    number: false,
                    focus,
                    select_all: false,
                    invalid,
                },
            )
        },
    );
    out.controls.push((control, shown.control));
    match shown.inner.intent {
        Some(patmos_kit::TextIntent::Changed) => out.intents.push(intent(text)),
        Some(patmos_kit::TextIntent::Committed) => {
            out.intents.push(intent(text));
            out.intents.push(Intent::Save);
        }
        None => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn pick(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    salt: &str,
    labels: &[&str],
    selected: Option<usize>,
    control_of: impl Fn(usize) -> Control,
    out: &mut Out,
    intent_of: impl Fn(usize) -> Intent,
) {
    if rect.width() <= 0.0 || labels.is_empty() {
        return;
    }
    let mut child = place(ui, rect, salt);
    let response = patmos_kit::choice_grid(
        &mut child,
        m,
        salt,
        ChoiceGrid {
            labels,
            selected,
            columns: labels.len(),
            enabled: true,
            item_enabled: &[],
            width: rect.width() / m.scale,
        },
    );
    let columns = labels.len() as f32;
    let cell_w = response.rect.width() / columns;
    for index in 0..labels.len() {
        let cell = Rect::from_min_size(
            Pos2::new(
                response.rect.left() + index as f32 * cell_w,
                response.rect.top(),
            ),
            Vec2::new(cell_w, response.rect.height()),
        );
        out.controls.push((control_of(index), cell));
    }
    if let Some(patmos_kit::ChoiceIntent::Choose(index)) = response.intent {
        out.intents.push(intent_of(index));
    }
}

/// The question over the whole window: Esc and "Cancelar" keep it, the red button deletes.
pub(super) fn confirm_delete(ui: &egui::Ui, m: Metrics, tr: &Tr, name: &str, out: &mut Out) {
    if !asking_delete(ui.ctx()) {
        return;
    }
    let ctx = ui.ctx().clone();
    let title = tr.t("an-delete-title");
    let body = tr.t_args("an-delete-body", &[("name", name.to_owned())]);
    let yes = tr.t("delete-confirm");
    let no = tr.t("cancel");
    let response = patmos_kit::confirm(
        &ctx,
        m,
        "announce-delete-confirm",
        Confirm {
            title: &title,
            body: &body,
            confirm_label: &yes,
            cancel_label: &no,
            danger: true,
        },
    );
    out.controls.push((Control::DeleteYes, response.confirm));
    out.controls.push((Control::DeleteNo, response.cancel));
    match response.intent {
        Some(patmos_kit::ConfirmIntent::Confirm) => {
            set_asking_delete(&ctx, false);
            out.intents.push(Intent::Delete);
        }
        Some(patmos_kit::ConfirmIntent::Cancel) => set_asking_delete(&ctx, false),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::{SizeChoice, window_metrics};
    use super::*;

    fn tr() -> Tr {
        Tr::new("pt-BR")
    }

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    const AREA: Rect = Rect {
        min: Pos2::new(40.0, 40.0),
        max: Pos2::new(720.0, 640.0),
    };
    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);

    fn edit<'a>(name: &'a str, text: &'a str) -> Edit<'a> {
        Edit {
            chosen: true,
            name,
            text,
            pos: AnnouncePos::Bottom,
            motion: AnnounceMotion::Still,
            secs: Some(30),
            on_air: false,
            focus_text: false,
            output_aspect: 16.0 / 9.0,
        }
    }

    fn render(ctx: &egui::Context, tr: &Tr, state: &Edit<'_>, events: Vec<egui::Event>) -> Out {
        let metrics = window_metrics(WINDOW, SizeChoice::Auto);
        let mut out = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
                events,
                ..Default::default()
            },
            |ui| {
                out = Some(editor(ui, AREA, metrics, tr, state));
            },
        )
        .drop_without_applying_deltas();
        out.expect("a frame")
    }

    fn click_at(at: Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        vec![egui::Event::PointerMoved(at), button(true), button(false)]
    }

    fn click(state: &Edit<'_>, at: Control) -> Vec<Intent> {
        let ctx = fresh();
        let _ = render(&ctx, &tr(), state, Vec::new());
        let first = render(&ctx, &tr(), state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(control, _)| *control == at)
            .unwrap_or_else(|| panic!("{at:?} was not drawn"))
            .1
            .center();
        render(&ctx, &tr(), state, click_at(pos)).intents
    }

    fn rects(state: &Edit<'_>) -> Vec<(Control, Rect)> {
        let ctx = fresh();
        let _ = render(&ctx, &tr(), state, Vec::new());
        render(&ctx, &tr(), state, Vec::new()).controls
    }

    #[test]
    fn each_control_asks_for_its_own_intent() {
        let state = edit("Portas", "Abertas");
        assert_eq!(
            click(&state, Control::Pos(0)),
            [Intent::Pos(AnnouncePos::Top)]
        );
        assert_eq!(
            click(&state, Control::Pos(1)),
            [Intent::Pos(AnnouncePos::Centre)]
        );
        assert_eq!(
            click(&state, Control::Motion(1)),
            [Intent::Motion(AnnounceMotion::Scrolling)]
        );
        assert_eq!(click(&state, Control::Secs(0)), [Intent::Secs(Some(10))]);
        assert_eq!(click(&state, Control::Secs(2)), [Intent::Secs(Some(60))]);
        assert_eq!(click(&state, Control::Forever), [Intent::Secs(None)]);
    }

    #[test]
    fn a_duration_that_is_not_a_preset_chooses_no_cell() {
        let mut state = edit("Portas", "Abertas");
        state.secs = Some(20);
        let drawn = rects(&state);
        assert!(drawn.iter().any(|(c, _)| *c == Control::Secs(0)));
        assert!(drawn.iter().any(|(c, _)| *c == Control::Forever));
        assert_eq!(click(&state, Control::Secs(1)), [Intent::Secs(Some(30))]);
    }

    #[test]
    fn the_editor_keeps_its_place_whatever_is_chosen() {
        let quiet = edit("Portas", "Abertas");
        let mut busy = edit(
            "Um nome bem mais longo do que o primeiro",
            "Um texto bem mais longo do que o primeiro, que ainda cabe numa linha.",
        );
        busy.pos = AnnouncePos::Top;
        busy.motion = AnnounceMotion::Scrolling;
        busy.secs = Some(20);
        let a = rects(&quiet);
        let b = rects(&busy);
        for control in [
            Control::Preview,
            Control::Name,
            Control::Text,
            Control::Pos(0),
            Control::Pos(2),
            Control::Motion(0),
            Control::Secs(1),
            Control::Forever,
        ] {
            let find =
                |all: &[(Control, Rect)]| all.iter().find(|(c, _)| *c == control).map(|x| x.1);
            assert_eq!(find(&a), find(&b), "{control:?} moved");
        }
    }

    #[test]
    fn the_editor_fits_the_area_in_both_languages() {
        for language in ["pt-BR", "en"] {
            let tr = Tr::new(language);
            let ctx = fresh();
            let state = edit("Portas", "Abertas");
            let _ = render(&ctx, &tr, &state, Vec::new());
            let out = render(&ctx, &tr, &state, Vec::new());
            for (control, rect) in &out.controls {
                assert!(
                    AREA.expand(0.5).contains_rect(*rect),
                    "{language}: {control:?} {rect:?} leaves {AREA:?}"
                );
            }
        }
    }

    #[test]
    fn nothing_chosen_draws_no_form() {
        let ctx = fresh();
        let state = Edit {
            chosen: false,
            name: "",
            text: "",
            pos: AnnouncePos::Top,
            motion: AnnounceMotion::Still,
            secs: Some(30),
            on_air: false,
            focus_text: false,
            output_aspect: 16.0 / 9.0,
        };
        let _ = render(&ctx, &tr(), &state, Vec::new());
        let out = render(&ctx, &tr(), &state, Vec::new());
        assert!(out.controls.is_empty());
    }

    #[test]
    fn delete_asks_first_and_only_the_red_button_deletes() {
        let tr = tr();
        let ctx = fresh();
        let metrics = window_metrics(WINDOW, SizeChoice::Auto);
        let draw = |ctx: &egui::Context, events: Vec<egui::Event>| {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let mut shown = Out {
                        intents: Vec::new(),
                        controls: Vec::new(),
                    };
                    confirm_delete(ui, metrics, &tr, "Portas", &mut shown);
                    out = Some(shown);
                },
            )
            .drop_without_applying_deltas();
            out.expect("a frame")
        };
        set_asking_delete(&ctx, true);
        let _ = draw(&ctx, Vec::new());
        let open = draw(&ctx, Vec::new());
        let no = open
            .controls
            .iter()
            .find(|(c, _)| *c == Control::DeleteNo)
            .expect("cancel")
            .1
            .center();
        let cancelled = draw(&ctx, click_at(no));
        assert!(cancelled.intents.is_empty());
        set_asking_delete(&ctx, true);
        let _ = draw(&ctx, Vec::new());
        let open = draw(&ctx, Vec::new());
        let yes = open
            .controls
            .iter()
            .find(|(c, _)| *c == Control::DeleteYes)
            .expect("confirm")
            .1
            .center();
        let deleted = draw(&ctx, click_at(yes));
        assert_eq!(deleted.intents, [Intent::Delete]);
    }

    #[test]
    fn a_typed_duration_is_a_whole_number_in_range() {
        assert_eq!(parse_secs("45"), Some(45));
        assert_eq!(parse_secs(" 3600 "), Some(3600));
        assert_eq!(parse_secs("0"), None);
        assert_eq!(parse_secs("3601"), None);
        assert_eq!(parse_secs("1.5"), None);
        assert_eq!(parse_secs(""), None);
    }

    #[test]
    fn the_detail_line_follows_where_how_and_how_long() {
        let tr = tr();
        assert_eq!(
            detail_line(&tr, AnnouncePos::Bottom, AnnounceMotion::Still, Some(30)),
            "embaixo · fixo · 30 s"
        );
        assert_eq!(
            detail_line(&tr, AnnouncePos::Centre, AnnounceMotion::Still, None),
            "no meio · fixo"
        );
        assert_eq!(
            detail_line(
                &tr,
                AnnouncePos::Bottom,
                AnnounceMotion::Scrolling,
                Some(30)
            ),
            "embaixo · rolando"
        );
    }
}
