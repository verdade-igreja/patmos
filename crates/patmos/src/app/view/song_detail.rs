//! The song shown beside the library's list: its title, its versions as pills, its arrangement
//! and its slides as they will look, two across.
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. Which version is marked to
//! add, what renaming or deleting does, and the song editor are the application's.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{
    self, Button, Icon, IconButton, Metrics, TextInput, TextRole, Variant, Width, place, size,
    space,
};

use super::purpose::{Purpose, PurposeExt};
use super::song_page::{Slide, slide_grid};

/// "Editar" beside the title.
const EDIT_W: f32 = 96.0;
/// The "•••" menu.
const MENU_W: f32 = 220.0;
/// A version pill, at its widest.
const PILL_MAX_W: f32 = 160.0;
const PILL_MIN_W: f32 = 72.0;
const RENAME_BUTTON_W: f32 = 96.0;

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
    Slides,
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

    // The title, "Editar" and "•••" on one line.
    let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), control));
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
        small.clone(),
        theme.text.muted,
        Align2::LEFT_CENTER,
    );
    y = line.bottom() + m.space(space::MD);

    // The versions, or the rename row while one is renamed.
    let row = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), control));
    if let Some(name) = state.rename {
        rename_row(ui, row, m, tr, name, &mut out);
    } else {
        pills(ui, row, m, state, &mut out);
    }
    y = row.bottom() + m.space(space::MD);

    // "ARRANJO" and the steps.
    let line = Rect::from_min_size(
        Pos2::new(rect.left(), y),
        Vec2::new(rect.width(), m.px(size::HELP_H)),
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
    let text = patmos_kit::ellipsize(ui, state.arrangement, small.clone(), steps.width());
    patmos_kit::paint_text(
        ui,
        steps,
        &text,
        small,
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    y = line.bottom() + m.space(space::MD);

    let grid = Rect::from_min_max(Pos2::new(rect.left(), y.min(rect.bottom())), rect.max);
    if grid.height() > 0.0 {
        let _ = slide_grid(ui, grid, m, "preview-slides", state.slides, None, 2);
        out.controls.push((Control::Slides, grid));
    }
    out
}

/// The version pills, one line; the one looked at is lit. Their widths share the line.
fn pills(ui: &mut egui::Ui, row: Rect, m: Metrics, state: &State<'_>, out: &mut Out) {
    let count = state.versions.len();
    if count == 0 {
        return;
    }
    let gap = m.space(space::XS);
    let share = ((row.width() - gap * (count as f32 - 1.0)) / count as f32) / m.scale;
    let width = share.clamp(PILL_MIN_W.min(share), PILL_MAX_W);
    for (index, name) in state.versions.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(row.left() + index as f32 * (m.px(width) + gap), row.top()),
            Vec2::new(m.px(width), row.height()),
        );
        if rect.right() > row.right() + 0.5 {
            break;
        }
        let mut at = place(ui, rect, ("preview-version", index));
        if Button::new(name)
            .variant(Variant::Outline)
            .on(index == state.looking)
            .width(Width::Fixed(width))
            .show(&mut at, m, ("preview-version", index))
            .intent
            .is_some()
        {
            out.intents.push(Intent::Choose(index));
        }
        out.controls.push((Control::Version(index), rect));
    }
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
            title: "Grande é o Senhor",
            line: "Banda · 7 slides",
            versions,
            looking: 0,
            arrangement: "Verso 1 · Coro · Verso 2 · Coro",
            slides,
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
            place_of(&renaming, Control::Slides),
            place_of(&looking, Control::Slides)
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
