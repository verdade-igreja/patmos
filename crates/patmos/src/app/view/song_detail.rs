//! The song shown beside the library's list: its title, its versions as pills sized to their
//! labels, its arrangement as pills, and its words, slide by slide, under a picture of one.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. Which version is marked to
//! add, what renaming or deleting does, and the song editor are the application's.

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{
    self, Button, Icon, IconButton, Metrics, TextInput, TextRole, Variant, Width, place, radius,
    size, space,
};

use super::purpose::{Purpose, PurposeExt};
use super::song_page::{Slide, SlideLook};

/// "Editar" beside the title.
const EDIT_W: f32 = 96.0;
/// The "•••" menu.
const MENU_W: f32 = 220.0;
/// A version or arrangement pill.
const PILL_H: f32 = 28.0;
/// The picture is drawn only with this much room left for the name and the words.
const UNDER_PICTURE: f32 = 220.0;
const RENAME_BUTTON_W: f32 = 96.0;
const HAIRLINE: f32 = 1.0;

/// What the preview shows.
pub(crate) struct State<'a> {
    pub title: &'a str,
    /// "Artista · 7 slides".
    pub line: &'a str,
    /// The version names, in order.
    pub versions: &'a [String],
    /// The version looked at, and marked to add.
    pub looking: usize,
    /// The arrangement's steps, as one line.
    pub arrangement: &'a str,
    pub slides: &'a [Slide],
    pub look: &'a SlideLook,
    /// The slide of the line a search found: outlined, and brought into sight once.
    pub found: Option<usize>,
    /// The name being typed while renaming the version looked at.
    pub rename: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    /// A version pill: looks at it and marks it.
    Choose(usize),
    /// "Nova versão": the song editor on a copy of the version looked at.
    AddVersion,
    /// "Editar": the song editor on the version looked at.
    Edit,
    StartRename,
    RenameText(String),
    RenameSave,
    RenameCancel,
    /// "Apagar versão": the confirmation asks first.
    Delete,
    /// "Exportar música".
    Export,
    /// "Excluir música": the confirmation asks first.
    DeleteSong,
}

/// A control the preview drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Version(usize),
    Edit,
    More,
    RenameField,
    RenameSave,
    RenameCancel,
    Picture,
    Words,
}

#[derive(Default)]
pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// Draws the preview in `rect`, the right column of the library page.
pub(super) fn body(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>) -> Out {
    let mut out = Out::default();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return out;
    }
    let theme = ui.theme();
    let control = m.px(size::CONTROL);
    let gap = m.space(space::SM);

    // The picture of one slide, when the words still have room under it.
    let picture_h = rect.width() * 9.0 / 16.0;
    let mut first = rect.top();
    if rect.height() - picture_h >= m.px(UNDER_PICTURE) {
        let at = Rect::from_min_size(rect.min, Vec2::new(rect.width(), picture_h));
        picture(ui, at, m, state);
        out.controls.push((Control::Picture, at));
        first = at.bottom() + m.space(space::MD);
    }

    // The title, "Editar" and "•••" on one line.
    let top = Rect::from_min_size(
        Pos2::new(rect.left(), first),
        Vec2::new(rect.width(), control),
    );
    let more = Rect::from_min_size(
        Pos2::new(top.right() - control, top.top()),
        Vec2::splat(control),
    );
    let edit = Rect::from_min_size(
        Pos2::new(more.left() - gap - m.px(EDIT_W), top.top()),
        Vec2::new(m.px(EDIT_W), control),
    );
    let title = Rect::from_min_max(
        top.min,
        Pos2::new((edit.left() - gap).max(top.left()), top.bottom()),
    );
    let font = m.strong(TextRole::Title);
    let shown = patmos_kit::ellipsize(ui, state.title, font.clone(), title.width());
    patmos_kit::paint_text(
        ui,
        title,
        &shown,
        font,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let label = tr.t("version-edit");
    let mut at = place(ui, edit, "preview-edit");
    if Button::new(&label)
        .variant(Variant::Outline)
        .icon(Icon::Pencil)
        .width(Width::Fixed(EDIT_W))
        .show(&mut at, m, "preview-edit")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Edit);
    }
    out.controls.push((Control::Edit, edit));
    more_menu(ui, more, m, tr, state, &mut out);

    let mut y = top.bottom() + m.space(space::XS);
    let line = Rect::from_min_size(
        Pos2::new(rect.left(), y),
        Vec2::new(rect.width(), m.px(size::HELP_H)),
    );
    let small = m.font(TextRole::Small);
    let text = patmos_kit::ellipsize(ui, state.line, small.clone(), line.width());
    patmos_kit::paint_text(
        ui,
        line,
        &text,
        small,
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    y = line.bottom() + m.space(space::MD);

    // The versions, or the rename row while one is renamed. One version needs no pill.
    if state.rename.is_some() || state.versions.len() > 1 {
        let row = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), control));
        if let Some(name) = state.rename {
            rename_row(ui, row, m, tr, name, &mut out);
        } else {
            pills(ui, row, m, state, &mut out);
        }
        y = row.bottom() + m.space(space::MD);
    }

    if super::song_page::ARRANGEMENT {
        // "ARRANJO" and the steps, as pills. The band is fixed so the slides do not move.
        let line = Rect::from_min_size(
            Pos2::new(rect.left(), y),
            Vec2::new(rect.width(), m.px(PILL_H)),
        );
        let caption = tr.t("preview-arrangement").to_uppercase();
        let caption_font = m.strong(TextRole::Caption);
        let caption_w = ui
            .painter()
            .layout_no_wrap(caption.clone(), caption_font.clone(), theme.text.muted)
            .size()
            .x;
        patmos_kit::paint_text(
            ui,
            line,
            &caption,
            caption_font,
            theme.text.muted,
            Align2::LEFT_CENTER,
        );
        let steps = Rect::from_min_max(
            Pos2::new(
                (line.left() + caption_w + gap).min(line.right()),
                line.top(),
            ),
            line.max,
        );
        arrangement_pills(ui, steps, m, state.arrangement);
        y = line.bottom() + m.space(space::MD);
    }

    let words = Rect::from_min_max(Pos2::new(rect.left(), y.min(rect.bottom())), rect.max);
    if words.height() > 0.0 && words.width() > 0.0 {
        lyrics(ui, words, m, state);
        out.controls.push((Control::Words, words));
    }
    out
}

/// The slide a search found, else the first, as the output would show it.
fn picture(ui: &egui::Ui, rect: Rect, m: Metrics, state: &State<'_>) {
    let theme = ui.theme();
    ui.painter()
        .rect_filled(rect, m.radius(radius::SM), theme.surface.backdrop);
    let shown = state.found.and_then(|at| state.slides.get(at));
    let Some(slide) = shown.or_else(|| state.slides.first()) else {
        return;
    };
    let [wide, high] = state.look.frame.map(|side| side.max(1) as f32);
    let scale = (rect.width() / wide).min(rect.height() / high);
    let screen = Rect::from_center_size(rect.center(), Vec2::new(wide, high) * scale);
    crate::output::paint_slide_scaled(
        &ui.painter_at(screen),
        screen,
        &slide.text,
        &state.look.template,
        state.look.frame,
    );
}

/// Every slide's name and lines, one under the other. The slide a search found has its name in
/// the accent colour and is brought into sight once.
fn lyrics(ui: &mut egui::Ui, area: Rect, m: Metrics, state: &State<'_>) {
    let seen = egui::Id::unique("preview-found");
    let now = (state.title.to_owned(), state.found);
    let before = ui.data_mut(|data| data.get_temp::<(String, Option<usize>)>(seen));
    let new = before.as_ref() != Some(&now);
    ui.data_mut(|data| data.insert_temp(seen, now));

    let step = m.px(size::HELP_H);
    let gap = m.space(space::MD);
    let heights: Vec<f32> = state
        .slides
        .iter()
        .map(|slide| step * (slide.text.lines().count() + 1) as f32)
        .collect();
    let full = heights.iter().map(|high| high + gap).sum();
    let mut child = place(ui, area, "preview-words");
    child.set_clip_rect(area.intersect(ui.clip_rect()));
    patmos_kit::scroll_y(&mut child, "preview-words", |ui| {
        let (content, _) = ui.allocate_exact_size(Vec2::new(area.width(), full), Sense::hover());
        let width = content.width() - ui.spacing().scroll.allocated_width();
        let mut top = content.top();
        for (index, (slide, high)) in state.slides.iter().zip(&heights).enumerate() {
            let block =
                Rect::from_min_size(Pos2::new(content.left(), top), Vec2::new(width, *high));
            top = block.bottom() + gap;
            let found = state.found == Some(index);
            if found && new {
                ui.scroll_to_rect(block, Some(egui::Align::Center));
            }
            if !ui.clip_rect().intersects(block) {
                continue;
            }
            let theme = ui.theme();
            let name_ink = if found {
                theme.accent.light
            } else {
                theme.text.muted
            };
            let mut line = Rect::from_min_size(block.min, Vec2::new(width, step));
            let lines = std::iter::once((
                slide.caption.as_str(),
                m.strong(TextRole::Caption),
                name_ink,
            ))
            .chain(
                slide
                    .text
                    .lines()
                    .map(|text| (text, m.font(TextRole::Body), theme.text.primary)),
            );
            for (text, font, ink) in lines {
                let shown = patmos_kit::ellipsize(ui, text, font.clone(), width);
                patmos_kit::paint_text(ui, line, &shown, font, ink, Align2::LEFT_CENTER);
                line = line.translate(Vec2::new(0.0, step));
            }
        }
    });
}

/// The version pills, one line, each as wide as its label. The one looked at is outlined.
/// Widths come from the strong face, so choosing one does not move the others.
fn pills(ui: &mut egui::Ui, row: Rect, m: Metrics, state: &State<'_>, out: &mut Out) {
    let gap = m.space(space::SM);
    let h = m.px(PILL_H).min(row.height());
    let y = row.center().y - h * 0.5;
    let mut x = row.left();
    for (index, name) in state.versions.iter().enumerate() {
        let room = row.right() - x;
        if room <= gap {
            break;
        }
        let w = pill_width(ui, m, name, TextRole::Body).min(room);
        let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
        let response = ui
            .interact(
                rect,
                ui.scope_id().with(("preview-version", index)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let on = index == state.looking;
        let hover = ui
            .ctx()
            .animate_bool(response.id.with("hover"), response.hovered() && !on);
        paint_pill(ui, rect, m, name, TextRole::Body, on, hover);
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                egui::CornerRadius::same(m.radius(radius::FULL)),
                Stroke::new(m.px(size::FOCUS_RING), ui.theme().border.focus),
                StrokeKind::Inside,
            );
        }
        if response.clicked() {
            out.intents.push(Intent::Choose(index));
        }
        out.controls.push((Control::Version(index), rect));
        x = rect.right() + gap;
    }
}

/// The arrangement line, split on " · ", each step a pill. Long names stay; short ones
/// ("V1", "C") are already short in the string the view is given.
fn arrangement_pills(ui: &egui::Ui, row: Rect, m: Metrics, line: &str) {
    if line.is_empty() || row.width() <= 0.0 {
        return;
    }
    let gap = m.space(space::XS);
    let h = m.px(PILL_H).min(row.height());
    let y = row.center().y - h * 0.5;
    let mut x = row.left();
    for step in line.split(" · ") {
        let step = step.trim();
        if step.is_empty() {
            continue;
        }
        let room = row.right() - x;
        if room <= gap {
            break;
        }
        let w = pill_width(ui, m, step, TextRole::Small).min(room);
        let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
        paint_pill(ui, rect, m, step, TextRole::Small, false, 0.0);
        x = rect.right() + gap;
    }
}

/// Width of a pill from the strong face of `role`, so a chosen pill keeps its rectangle.
fn pill_width(ui: &egui::Ui, m: Metrics, label: &str, role: TextRole) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(label.to_owned(), m.strong(role), egui::Color32::WHITE)
        .size()
        .x;
    text + 2.0 * m.space(space::LG)
}

/// A rounded pill. `on` is the soft accent fill and a hairline outline; the rest is a card fill.
/// `hover` is 0–1, already animated by the caller.
fn paint_pill(
    ui: &egui::Ui,
    rect: Rect,
    m: Metrics,
    label: &str,
    role: TextRole,
    on: bool,
    hover: f32,
) {
    let theme = ui.theme();
    let corner = egui::CornerRadius::same(m.radius(radius::FULL));
    let fill = if on {
        theme.accent.bg
    } else {
        theme
            .surface
            .control
            .lerp_to_gamma(theme.surface.hover, hover)
    };
    ui.painter().rect_filled(rect, corner, fill);
    if on {
        ui.painter().rect_stroke(
            rect,
            corner,
            Stroke::new(m.px(HAIRLINE), theme.accent.base),
            StrokeKind::Inside,
        );
    }
    let font = if on { m.strong(role) } else { m.font(role) };
    let text = patmos_kit::ellipsize(
        ui,
        label,
        font.clone(),
        (rect.width() - 2.0 * m.space(space::MD)).max(0.0),
    );
    patmos_kit::paint_text(
        ui,
        rect,
        &text,
        font,
        theme.text.primary,
        Align2::CENTER_CENTER,
    );
}

/// The name field, "Salvar" and "Cancelar".
fn rename_row(ui: &mut egui::Ui, row: Rect, m: Metrics, tr: &Tr, name: &str, out: &mut Out) {
    let gap = m.space(space::XS);
    let button_w = m.px(RENAME_BUTTON_W);
    let cancel = Rect::from_min_size(
        Pos2::new(row.right() - button_w, row.top()),
        Vec2::new(button_w, row.height()),
    );
    let save = Rect::from_min_size(
        Pos2::new(cancel.left() - gap - button_w, row.top()),
        Vec2::new(button_w, row.height()),
    );
    let field = Rect::from_min_max(
        row.min,
        Pos2::new((save.left() - gap).max(row.left()), row.bottom()),
    );
    let mut text = name.to_owned();
    let hint = tr.t("version-rename-hint");
    let mut child = place(ui, field, "preview-rename");
    let response = patmos_kit::edit_in(
        &mut child,
        m,
        field,
        TextInput {
            text: &mut text,
            hint: &hint,
            enabled: true,
            on: true,
            width: field.width() / m.scale,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: false,
        },
    );
    out.controls.push((Control::RenameField, field));
    match response.intent {
        Some(patmos_kit::TextIntent::Changed) => out.intents.push(Intent::RenameText(text)),
        Some(patmos_kit::TextIntent::Committed)
            if ui.input(|input| input.key_pressed(egui::Key::Enter)) =>
        {
            out.intents.push(Intent::RenameSave);
        }
        _ => {}
    }
    for (control, rect, key, intent, purpose) in [
        (
            Control::RenameSave,
            save,
            "save",
            Intent::RenameSave,
            Purpose::Save,
        ),
        (
            Control::RenameCancel,
            cancel,
            "cancel",
            Intent::RenameCancel,
            Purpose::Plain,
        ),
    ] {
        let label = tr.t(key);
        let mut at = place(ui, rect, ("preview-rename", control));
        if Button::new(&label)
            .purpose(purpose)
            .width(Width::Fill)
            .show(&mut at, m, ("preview-rename", control))
            .intent
            .is_some()
        {
            out.intents.push(intent);
        }
        out.controls.push((control, rect));
    }
}

/// "•••": the version's and the song's rarer actions.
fn more_menu(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let theme = ui.theme();
    let tip = tr.t("preview-more");
    let mut at = place(ui, rect, "preview-more");
    let clicked = IconButton::new(Icon::Dots, &tip)
        .variant(Variant::Ghost)
        .show(&mut at, m, "preview-more")
        .intent
        .is_some();
    out.controls.push((Control::More, rect));
    let popup = egui::Popup::new(
        ui.scope_id().with("preview-more-menu"),
        ui.ctx().clone(),
        rect,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let many = state.versions.len() > 1;
    let entries = [
        ("preview-new-version", Intent::AddVersion, true),
        ("preview-rename-version", Intent::StartRename, true),
        ("preview-delete-version", Intent::Delete, many),
        ("export-song", Intent::Export, true),
        ("delete-song", Intent::DeleteSong, true),
    ];
    let mut picked = None;
    let _ = patmos_kit::Menu::new(MENU_W).show(popup, m, &theme, |body| {
        for (key, intent, enabled) in entries {
            if body
                .item(&tr.t(key))
                .enabled(enabled)
                .danger(matches!(intent, Intent::Delete | Intent::DeleteSong))
                .show()
                .intent
                .is_some()
            {
                picked = Some(intent);
                body.close();
            }
        }
    });
    out.intents.extend(picked);
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Vec2 = Vec2::new(1280.0, 680.0);

    fn fresh() -> egui::Context {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        ctx
    }

    fn names(count: usize) -> Vec<String> {
        ["Original", "Acústico", "Curto", "Longo"]
            .iter()
            .take(count)
            .map(|name| (*name).to_owned())
            .collect()
    }

    fn slides(count: usize) -> Vec<Slide> {
        (0..count)
            .map(|index| Slide {
                caption: format!("{} · Verso", index + 1),
                text: "Linha um\nLinha dois".to_owned(),
                row: index,
            })
            .collect()
    }

    fn sample<'a>(
        versions: &'a [String],
        slides: &'a [Slide],
        rename: Option<&'a str>,
    ) -> State<'a> {
        State {
            look: super::super::song_page::SlideLook::sample(),
            title: "Grande é o Senhor",
            line: "Banda · 7 slides",
            versions,
            looking: 0,
            arrangement: "Verso 1 · Coro · Verso 2 · Coro",
            slides,
            found: None,
            rename,
        }
    }

    fn render(
        ctx: &egui::Context,
        tr: &Tr,
        rect: Rect,
        state: &State<'_>,
        events: Vec<egui::Event>,
    ) -> Out {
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
        out.expect("a frame")
    }

    fn area() -> Rect {
        Rect::from_min_size(Pos2::new(600.0, 120.0), Vec2::new(560.0, 460.0))
    }

    fn click(state: &State<'_>, control: Control) -> Vec<Intent> {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let rect = area();
        let _ = render(&ctx, &tr, rect, state, Vec::new());
        let first = render(&ctx, &tr, rect, state, Vec::new());
        let pos = first
            .controls
            .iter()
            .find(|(found, _)| *found == control)
            .unwrap_or_else(|| panic!("{control:?} was not drawn"))
            .1
            .center();
        let press = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = render(
            &ctx,
            &tr,
            rect,
            state,
            vec![egui::Event::PointerMoved(pos), press(true)],
        );
        render(&ctx, &tr, rect, state, vec![press(false)]).intents
    }

    #[test]
    fn a_pill_chooses_its_version_and_editar_edits() {
        let versions = names(2);
        let slides = slides(3);
        let state = sample(&versions, &slides, None);
        assert_eq!(click(&state, Control::Version(1)), vec![Intent::Choose(1)]);
        assert_eq!(click(&state, Control::Edit), vec![Intent::Edit]);
    }

    #[test]
    fn renaming_shows_the_field_and_its_two_buttons_in_place_of_the_pills() {
        let versions = names(2);
        let slides = slides(3);
        let state = sample(&versions, &slides, Some("Novo"));
        assert_eq!(click(&state, Control::RenameSave), vec![Intent::RenameSave]);
        assert_eq!(
            click(&state, Control::RenameCancel),
            vec![Intent::RenameCancel]
        );
    }

    #[test]
    fn the_controls_keep_their_rectangles_whatever_the_version_or_the_rename() {
        let ctx = fresh();
        let tr = Tr::new("pt-BR");
        let rect = area();
        let versions = names(3);
        let slides = slides(5);
        let place_of = |state: &State<'_>, control: Control| {
            render(&ctx, &tr, rect, state, Vec::new())
                .controls
                .into_iter()
                .find(|(found, _)| *found == control)
                .map(|(_, rect)| rect)
        };
        let mut looking = sample(&versions, &slides, None);
        let first = place_of(&looking, Control::Version(1));
        looking.looking = 2;
        assert_eq!(place_of(&looking, Control::Version(1)), first);
        let renaming = sample(&versions, &slides, Some("Nome"));
        assert_eq!(
            place_of(&renaming, Control::Edit),
            place_of(&looking, Control::Edit)
        );
        assert_eq!(
            place_of(&renaming, Control::Words),
            place_of(&looking, Control::Words)
        );
        for state in [&looking, &renaming] {
            for (_, placed) in render(&ctx, &tr, rect, state, Vec::new()).controls {
                assert!(
                    rect.expand(0.5).contains_rect(placed),
                    "{placed:?} leaves {rect:?}"
                );
            }
        }
    }
}
