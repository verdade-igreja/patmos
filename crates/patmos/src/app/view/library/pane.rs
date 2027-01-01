//! The side panel of the library: everything about the chosen item and everything to do with it
//! (ticket 16-03). Anúncios keeps its list and editor.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Vec2};
use patmos_kit::{
    self, Button, Metrics, TextRole, ThemeExt, Variant, Width, place, radius, size, space,
};

use super::super::FundoPicture;
use super::super::run_order::Library;
use super::{Control, Intent, Out, PLAIN_KEY, Row, State, choose_reason, song_detail, wall};
use crate::i18n::Tr;

const PANE_W: f32 = 400.0;
const PANE_SMALL_W: f32 = 264.0;
const EDIT_W: f32 = 88.0;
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

    // What has to do with a background: a file can stand behind the run order, a song can have
    // one of its own.
    let mut top = plain.top();
    if state.marked == 1
        && let Some((label, control_id, asked)) = background_action(state)
    {
        let at = plain.translate(Vec2::new(0.0, -(control + gap)));
        background_button(ui, at, m, &tr.t(label), control_id, asked, out);
        top = at.top();
        // A song that has one of its own can give it up.
        if let Intent::SongBackground(key) = chosen_intent(state)
            && state.worn.contains(&key)
        {
            let over = at.translate(Vec2::new(0.0, -(control + gap)));
            let none = Intent::NoSongBackground(key);
            background_button(
                ui,
                over,
                m,
                &tr.t("lib-song-no-background"),
                Control::NoSongBackground,
                if state.kind == Library::All {
                    wall::of(Library::Songs, none)
                } else {
                    none
                },
                out,
            );
            top = over.top();
        }
    }

    let content = Rect::from_min_max(inner.min, Pos2::new(inner.right(), top - gap));
    if content.height() <= 0.0 {
        return;
    }
    if state.marked > 1 {
        several(ui, content, m, tr, state);
    } else if let Some(preview) = &state.preview {
        let mut child = place(ui, content, "library-pane-song");
        child.set_clip_rect(content.intersect(ui.clip_rect()));
        let shown = song_detail::body(&mut child, content, m, tr, preview);
        out.intents
            .extend(shown.intents.into_iter().map(Intent::Preview));
    } else if let Some(index) = state.chosen.filter(|index| *index < state.rows.len()) {
        state.rows.row(index, &mut |row| {
            let kind = if state.kind == Library::All {
                row.kind
            } else {
                state.kind
            };
            item(
                ui,
                content,
                m,
                tr,
                row,
                kind,
                state.kind == Library::All,
                (state.playing, state.video_percent, state.links),
                out,
            );
        });
    } else {
        line(ui, content, m, &tr.t("lib-pick-item"));
    }
}

/// The heading "Ligado a" under `top` and a button for each name, as many as fit. Returns
/// where it ends; with nothing linked there is no heading.
fn linked(
    ui: &mut egui::Ui,
    rect: Rect,
    top: f32,
    m: Metrics,
    tr: &Tr,
    (links, make_lines): (&[String], usize),
    out: &mut Out,
) -> f32 {
    if links.is_empty() {
        return top;
    }
    let gap = m.space(space::SM);
    let height = m.px(size::CONTROL);
    let heading = Rect::from_min_size(
        Pos2::new(rect.left(), top + m.space(space::LG)),
        Vec2::new(rect.width(), m.px(size::HELP_H)),
    );
    let mut next = Pos2::new(rect.left(), heading.bottom() + m.space(space::XS));
    // The actions of "Criar a partir deste" come first: the names take what they leave.
    let head = m.space(space::LG) + m.px(size::HELP_H) + m.space(space::XS);
    let lines = make_lines as f32;
    let floor = if make_lines == 0 {
        rect.bottom()
    } else {
        rect.bottom() - head - lines * height - (lines - 1.0) * gap
    };
    if next.y + height > floor {
        return top;
    }
    let font = m.font(TextRole::Small);
    let words = tr.t("lib-linked-to");
    let shown = patmos_kit::ellipsize(ui, &words, font.clone(), heading.width());
    let ink = ui.theme().text.soft;
    patmos_kit::paint_text(ui, heading, &shown, font, ink, Align2::LEFT_CENTER);
    let mut bottom = next.y + height;
    let column = (rect.width() - gap) / 2.0;
    for (at, name) in links.iter().enumerate() {
        if at > 0 && at % 2 == 0 {
            next = Pos2::new(rect.left(), bottom + gap);
        }
        if next.y + height > floor {
            break;
        }
        let place_of = Rect::from_min_size(next, Vec2::new(column, height));
        let id = ("library-link", at);
        let mut child = place(ui, place_of, id);
        if Button::new(name)
            .variant(Variant::Outline)
            .width(Width::Fixed(column / m.scale))
            .show(&mut child, m, id)
            .intent
            .is_some()
        {
            out.intents.push(Intent::Link(at));
        }
        out.controls.push((Control::Link, place_of));
        bottom = place_of.bottom();
        next.x += column + gap;
    }
    bottom
}

/// The heading "Criar a partir deste" under `top` and its buttons, as many as fit.
fn make_buttons(
    ui: &mut egui::Ui,
    rect: Rect,
    top: f32,
    m: Metrics,
    tr: &Tr,
    makes: Vec<(String, &'static str, Control, Intent)>,
    out: &mut Out,
) {
    let gap = m.space(space::SM);
    let side = Vec2::new((rect.width() - gap) / 2.0, m.px(size::CONTROL));
    let heading = Rect::from_min_size(
        Pos2::new(rect.left(), top + m.space(space::LG)),
        Vec2::new(rect.width(), m.px(size::HELP_H)),
    );
    let first = Pos2::new(rect.left(), heading.bottom() + m.space(space::XS));
    if first.y + side.y > rect.bottom() {
        return;
    }
    let font = m.font(TextRole::Small);
    let words = tr.t("lib-make-from-this");
    let shown = patmos_kit::ellipsize(ui, &words, font.clone(), heading.width());
    let ink = ui.theme().text.soft;
    patmos_kit::paint_text(ui, heading, &shown, font, ink, Align2::LEFT_CENTER);
    for (place_of, (label, id, control, asked)) in makes.into_iter().enumerate() {
        let (line, column) = (place_of / 2, place_of % 2);
        let step = Vec2::new(column as f32 * (side.x + gap), line as f32 * (side.y + gap));
        let at = Rect::from_min_size(first + step, side);
        if at.bottom() > rect.bottom() {
            return;
        }
        let mut child = place(ui, at, id);
        if Button::new(&label)
            .variant(Variant::Outline)
            .width(Width::Fixed(side.x / m.scale))
            .show(&mut child, m, id)
            .intent
            .is_some()
        {
            out.intents.push(asked);
        }
        out.controls.push((control, at));
    }
}

/// The background action of the chosen item, without the kind "Tudo" wraps it in.
fn chosen_intent(state: &State<'_>) -> Intent {
    match background_action(state) {
        Some((_, _, Intent::Of(_, asked))) => *asked,
        Some((_, _, asked)) => asked,
        None => Intent::Plain,
    }
}

/// What the chosen item offers about a background: its words, its control and what it asks.
fn background_action(state: &State<'_>) -> Option<(&'static str, Control, Intent)> {
    let index = state.chosen.filter(|index| *index < state.rows.len())?;
    let mut action = None;
    state.rows.row(index, &mut |row| {
        let kind = if state.kind == Library::All {
            row.kind
        } else {
            state.kind
        };
        let (label, control, asked) = match kind {
            Library::Media => (
                "lib-pane-background",
                Control::UseBackground,
                Intent::UseAsBackground(row.key),
            ),
            Library::Songs => (
                "lib-song-background",
                Control::SongBackground,
                Intent::SongBackground(row.key),
            ),
            Library::Looks => (
                "lib-pane-background",
                Control::UseBackground,
                // ↵ on a fundo animado uses it.
                Intent::Add,
            ),
            _ => return,
        };
        // In "Tudo" the row's key carries its kind; the item's own id is what is asked for.
        action = Some(if state.kind == Library::All && kind != Library::Looks {
            (label, control, wall::of(kind, asked))
        } else {
            (label, control, asked)
        });
    });
    action
}

fn background_button(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    label: &str,
    control: Control,
    asked: Intent,
    out: &mut Out,
) {
    let salt = ("library-background", control == Control::NoSongBackground);
    let mut at = place(ui, rect, salt);
    if Button::new(label)
        .variant(Variant::Outline)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut at, m, salt)
        .intent
        .is_some()
    {
        out.intents.push(asked);
    }
    out.controls.push((control, rect));
}

/// One muted line in the middle.
fn line(ui: &mut egui::Ui, rect: Rect, m: Metrics, text: &str) {
    let font = m.font(TextRole::Body);
    let shown = patmos_kit::ellipsize(ui, text, font.clone(), rect.width());
    let ink = ui.theme().text.muted;
    patmos_kit::paint_text(ui, rect, &shown, font, ink, Align2::CENTER_CENTER);
}

/// "3 escolhidos" and their names, as many as fit.
fn several(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>) {
    let step = m.px(size::HELP_H);
    let font = m.strong(TextRole::Title);
    let title = tr.t_args("lib-chosen-n", &[("count", state.marked.to_string())]);
    let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(size::CONTROL)));
    let ink = ui.theme().text.primary;
    patmos_kit::paint_text(ui, head, &title, font, ink, Align2::LEFT_CENTER);
    let mut top = head.bottom();
    let mut found = 0;
    for index in 0..state.rows.len() {
        if found == state.marked || top + step > rect.bottom() {
            break;
        }
        state.rows.row(index, &mut |row| {
            if !row.on {
                return;
            }
            found += 1;
            let at =
                Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), step));
            let font = m.font(TextRole::Small);
            let shown = patmos_kit::ellipsize(ui, row.title, font.clone(), at.width());
            let ink = ui.theme().text.soft;
            patmos_kit::paint_text(ui, at, &shown, font, ink, Align2::LEFT_CENTER);
            top += step;
        });
    }
}

/// The picture of the chosen item, its name with what changes it, and one line.
#[allow(clippy::too_many_arguments)]
fn item(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    row: &Row<'_>,
    kind: Library,
    all: bool,
    (playing, video_percent, links): (Option<&FundoPicture>, Option<u32>, &[String]),
    out: &mut Out,
) {
    let theme = ui.theme();
    let h = (rect.width() * 9.0 / 16.0).min(rect.height());
    let picture = Rect::from_min_size(rect.min, Vec2::new(rect.width(), h));
    wall::paint_picture(ui, picture, m, tr, row);
    if kind == Library::Looks
        && let Some(moving) = playing
    {
        super::super::fundo::paint_picture(ui, picture, m, moving);
        out.controls.push((Control::PlayingLook, picture));
    }
    let name = Rect::from_min_size(
        Pos2::new(rect.left(), picture.bottom() + m.space(space::MD)),
        Vec2::new(rect.width(), m.px(size::CONTROL)),
    );
    if name.bottom() > rect.bottom() {
        return;
    }
    // "Editar" opens what changes this kind today; a file has only its name to change.
    let edit = match kind {
        Library::Songs | Library::Slides => Some(("deck-edit", Intent::Edit(row.key))),
        Library::Media => Some(("deck-edit", Intent::EditFile(row.key))),
        // Its fields are in the tab of announcements.
        Library::Announcements => Some(("deck-edit", Intent::Edit(row.key))),
        Library::Looks => Some(("deck-edit", Intent::EditLook(row.key))),
        Library::All => None,
    };
    let mut words = name;
    if let Some((label, asked)) = edit {
        let button =
            Rect::from_min_max(Pos2::new(name.right() - m.px(EDIT_W), name.top()), name.max);
        words.max.x = button.left() - m.space(space::SM);
        let label = tr.t(label);
        let mut at = place(ui, button, "library-edit");
        if Button::new(&label)
            .variant(Variant::Outline)
            .width(Width::Fixed(EDIT_W))
            .show(&mut at, m, "library-edit")
            .intent
            .is_some()
        {
            out.intents
                .push(if all { wall::of(kind, asked) } else { asked });
        }
        out.controls.push((Control::Edit, button));
    }
    let font = m.strong(TextRole::Title);
    let shown = patmos_kit::ellipsize(ui, row.title, font.clone(), words.width());
    patmos_kit::paint_text(
        ui,
        words,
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
    // "Criar a partir deste": two to a line.
    let wrap = |asked| {
        if all { wall::of(kind, asked) } else { asked }
    };
    let makes: Vec<(String, &'static str, Control, Intent)> = match kind {
        Library::Looks => {
            // While it is being made the video's button says how far.
            let video = video_percent
                .map_or_else(|| tr.t("lib-make-video"), |percent| format!("{percent} %"));
            vec![
                (
                    tr.t("lib-make-image"),
                    "library-make-image",
                    Control::MakeImage,
                    wrap(Intent::MakeImage(row.key)),
                ),
                (
                    video,
                    "library-make-video",
                    Control::MakeVideo,
                    wrap(Intent::MakeVideo(row.key)),
                ),
                (
                    tr.t("lib-make-variation"),
                    "library-vary",
                    Control::Vary,
                    wrap(Intent::Vary(row.key)),
                ),
            ]
        }
        Library::Media => {
            let lyrics = (
                tr.t("lib-from-lyrics"),
                "library-make-lyrics",
                Control::MakeLyrics,
                wrap(Intent::MakeLyrics(row.key)),
            );
            let slides = (
                tr.t("lib-from-slides"),
                "library-make-slides",
                Control::MakeSlides,
                wrap(Intent::MakeSlides(row.key)),
            );
            // A video has its length for a detail; only a picture becomes slides.
            if row.detail.is_empty() {
                vec![slides, lyrics]
            } else {
                vec![lyrics]
            }
        }
        Library::Announcements => vec![(
            tr.t("lib-make-copy"),
            "library-make-copy",
            Control::CopyDeck,
            wrap(Intent::CopyAnnouncement(row.key)),
        )],
        Library::Slides => vec![(
            tr.t("lib-make-copy"),
            "library-make-copy",
            Control::CopyDeck,
            wrap(Intent::CopyDeck(row.key)),
        )],
        _ => Vec::new(),
    };
    let lines = makes.len().div_ceil(2);
    let top = linked(ui, rect, under.bottom(), m, tr, (links, lines), out);
    if !makes.is_empty() {
        make_buttons(ui, rect, top, m, tr, makes, out);
        return;
    }
    // How a song or an announcement begins. A song with no words has its title there.
    if !matches!(kind, Library::Songs | Library::Announcements) || row.slide == row.title {
        return;
    }
    let step = m.px(size::HELP_H);
    let mut top = under.bottom() + m.space(space::MD);
    for text in row.slide.lines() {
        if top + step > rect.bottom() {
            return;
        }
        let at = Rect::from_min_size(Pos2::new(rect.left(), top), Vec2::new(rect.width(), step));
        let font = m.font(TextRole::Body);
        let shown = patmos_kit::ellipsize(ui, text, font.clone(), at.width());
        patmos_kit::paint_text(
            ui,
            at,
            &shown,
            font,
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        top += step;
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
    // A fundo animado is not an item of the run order.
    let look = background_action(state).is_some_and(|(_, _, asked)| asked == Intent::Add);
    let why = tr.t(if look {
        "why-look"
    } else if state.locked {
        "run-locked"
    } else {
        choose_reason(state.kind)
    });
    let mut at = place(ui, rect, "library-add");
    if Button::new(&label)
        .why(&why)
        .variant(Variant::Default)
        .key("↵")
        .enabled(state.marked > 0 && !state.locked && !look)
        .width(Width::Fixed(rect.width() / m.scale))
        .show(&mut at, m, "library-add")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Add);
    }
    out.controls.push((Control::Add, rect));
}
