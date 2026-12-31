//! The song page: one version of one song in the centre column (part 05, `song-page-*`).
//!
//! The header carries the title and the author, edited in place, the version pills, "+" and a
//! Dots menu. The body has the lyrics on the left, with the slide split under them, and the
//! arrangement and the slides on the right. The foot says what was saved and holds "Pronto".
//!
//! The view takes plain data ([`State`]) and returns [`Intent`]s. Saving, undo and what the
//! lyrics make are the application's (`app/song_page.rs`).

use eframe::egui::{self, Align, Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    Button, Cut, Icon, IconButton, Metrics, SegmentIntent, Segmented, TextArea, TextInput,
    TextIntent, TextRole, ThemeExt, TooltipExt, Variant, Width, place, radius, size, space,
};

use crate::i18n::Tr;
use patmos_kit::arrows;

/// The lyrics column at most; the rest goes to the arrangement and the slides.
pub(super) const LYRICS_MAX_W: f32 = 420.0;
pub(super) const LYRICS_SHARE: f32 = 0.46;
/// A version pill and the "+" pill.
const CHIP_H: f32 = 28.0;
/// A slide picture is 16:9; its caption sits over it.
const SLIDE_CAPTION_H: f32 = 18.0;
/// The narrowest slide of the grid, at scale 1.
const SLIDE_MIN_W: f32 = 168.0;
const PRONTO_W: f32 = 132.0;
/// An arrangement row, and its name column.
const ARR_ROW_H: f32 = 28.0;
const ARR_NAME_W: f32 = 64.0;
/// The arrangement takes at most this share of the right column; longer lists scroll.
const ARR_MAX_SHARE: f32 = 0.5;
/// The title and the author keep at least this much of the header.
const NAMES_MIN_W: f32 = 160.0;
/// While the names are edited, the title box takes this share and the author the rest.
const TITLE_EDIT_SHARE: f32 = 0.6;
/// A row dropped this far outside the list leaves the arrangement.
const DROP_OUT: f32 = 24.0;
const MENU_W: f32 = 200.0;
const ADD_MENU_W: f32 = 220.0;

/// One step of the arrangement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub name: String,
    /// The section's first line; empty for an instrumental.
    pub first: String,
}

/// One slide the version makes. `row` is the arrangement step it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Slide {
    pub caption: String,
    pub text: String,
    pub row: usize,
}

pub(crate) struct State<'a> {
    pub title: &'a str,
    pub artist: &'a str,
    /// The song's version names, in order, and the one shown.
    pub versions: &'a [String],
    pub version: usize,
    pub text: &'a str,
    /// Lines per slide: `0` is a whole stanza.
    pub lines: usize,
    pub rows: &'a [Row],
    /// The page was opened from a run-order item: whose arrangement is edited.
    pub scope: Option<Scope>,
    pub chosen: Option<usize>,
    /// What "+ Adicionar seção" offers: the sections of the lyrics, then an instrumental.
    pub sections: &'a [String],
    pub slides: &'a [Slide],
    pub look: &'a SlideLook,
    /// The foot's line: saved, or why not.
    pub status: &'a str,
    /// The status is a problem: the version was not written.
    pub problem: bool,
    /// This version is on the church screen right now.
    pub on_air: bool,
    /// Emet sent another text for this song: "⋯" offers to compare them.
    pub can_compare: bool,
    /// There is a change "Desfazer" can take back.
    pub can_undo: bool,
}

/// Whose arrangement the page edits, when it was opened from a run-order item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scope {
    /// "Só neste roteiro"; else "Na música".
    pub here: bool,
    /// The item has an arrangement of its own, which "Usar o da música" drops.
    pub own: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    /// "Desfazer", beside "Voltar": the last change comes back.
    Undo,
    /// "Só neste roteiro" (`true`) or "Na música".
    Scope(bool),
    /// "Usar o da música": the item drops its own arrangement.
    Restore,
    Title(String),
    Artist(String),
    Version(usize),
    AddVersion,
    RenameVersion,
    DeleteVersion,
    /// "Comparar com a do Emet".
    Compare,
    Text(String),
    Lines(usize),
    Choose(usize),
    Move {
        from: usize,
        to: usize,
    },
    Remove(usize),
    /// An entry of [`State::sections`]: past the sections is the instrumental.
    AddSection(usize),
    Done,
}

/// A control the page drew, for the headless tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Control {
    Names,
    Version(usize),
    AddVersion,
    Dots,
    Lyrics,
    Split,
    ScopeHere,
    ScopeSong,
    Restore,
    Row(usize),
    AddSection,
    Slide(usize),
    Status,
    Done,
}

#[derive(Default)]
pub(crate) struct Out {
    pub intents: Vec<Intent>,
    pub controls: Vec<(Control, Rect)>,
}

/// The arrangement (the order of the sections, "Só neste roteiro") is not in use yet, so no
/// screen shows it. What is stored of it still plays.
pub(super) const ARRANGEMENT: bool = false;

const SCOPE_CELL_W: f32 = 112.0;
const RESTORE_W: f32 = 148.0;

/// "Só neste roteiro" or "Na música", then "Usar o da música".
fn scope_row(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, scope: Scope, out: &mut Out) {
    let cell = m.px(SCOPE_CELL_W);
    let seg = Rect::from_min_size(rect.min, Vec2::new(cell * 2.0, rect.height()));
    let (here, song) = (tr.t("song-page-scope-here"), tr.t("song-page-scope-song"));
    let mut at = place(ui, seg, "song-page-scope");
    let response = patmos_kit::segmented(
        &mut at,
        m,
        "song-page-scope",
        patmos_kit::Segmented {
            labels: &[&here, &song],
            selected: usize::from(!scope.here),
            enabled: true,
            width: SCOPE_CELL_W * 2.0,
        },
    );
    if let Some(patmos_kit::SegmentIntent::Select(index)) = response.intent {
        out.intents.push(Intent::Scope(index == 0));
    }
    for (index, control) in [Control::ScopeHere, Control::ScopeSong]
        .into_iter()
        .enumerate()
    {
        let at = seg.min + Vec2::new(index as f32 * cell, 0.0);
        out.controls.push((
            control,
            Rect::from_min_size(at, Vec2::new(cell, rect.height())),
        ));
    }
    // The smallest window has less than `RESTORE_W` left beside the two choices.
    let left = seg.right() + m.space(space::SM);
    let width = (rect.right() - left).min(m.px(RESTORE_W));
    let restore = Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::new(width, rect.height()));
    let mut at = place(ui, restore, "song-page-restore");
    if Button::new(&tr.t("song-page-restore"))
        .variant(Variant::Secondary)
        .enabled(scope.here && scope.own)
        .width(Width::Fixed(width / m.scale))
        .show(&mut at, m, "song-page-restore")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Restore);
    }
    out.controls.push((Control::Restore, restore));
}

/// The grip's dots on an arrangement row: their spacing and radius.
const GRIP_GAP: f32 = 4.0;
const GRIP_DOT: f32 = 1.0;

/// The split's buttons and the lines each one means.
pub(super) const SPLITS: [usize; 5] = [0, 1, 2, 3, 4];

/// The words of the split's buttons, one for each of [`SPLITS`].
pub(super) fn split_labels(tr: &Tr) -> [String; 5] {
    [
        tr.t("song-page-split-stanza"),
        tr.t("song-page-split-one"),
        "2".to_owned(),
        "3".to_owned(),
        "4".to_owned(),
    ]
}

/// The split button for `lines`. A count the buttons do not show lights none.
pub(crate) fn split_of(lines: usize) -> usize {
    SPLITS
        .iter()
        .position(|&split| split == lines)
        .unwrap_or(usize::MAX)
}

/// Where a dragged row lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drop {
    Move { from: usize, to: usize },
    Remove(usize),
    Stay,
}

/// The drop of row `from` released at `pos`. `list` is the rows' rectangle, the first row's top
/// at `top`, one row every `pitch`. Out of the list by more than `out` removes the row.
pub(crate) fn drop_of(
    pos: Pos2,
    list: Rect,
    top: f32,
    pitch: f32,
    rows: usize,
    from: usize,
    out: f32,
) -> Drop {
    if !list.expand(out).contains(pos) {
        return Drop::Remove(from);
    }
    if pitch <= 0.0 || rows == 0 {
        return Drop::Stay;
    }
    let slot = (((pos.y - top) / pitch) + 0.5).floor().max(0.0) as usize;
    let slot = slot.min(rows);
    let to = if slot > from { slot - 1 } else { slot };
    if to == from {
        Drop::Stay
    } else {
        Drop::Move { from, to }
    }
}

/// The header's places right of the frame's divider. A function of the header, the scale and
/// the version names' widths, never of which version is chosen or whether a name is edited.
struct Header {
    names: Rect,
    pills: Vec<(usize, Rect)>,
    plus: Rect,
    dots: Rect,
}

fn pill_width(ui: &egui::Ui, m: Metrics, label: &str) -> f32 {
    // The strong font is the wider one, so the chosen pill fits in the same rectangle.
    ui.painter()
        .layout_no_wrap(
            label.to_owned(),
            m.strong(TextRole::Small),
            ui.theme().text.primary,
        )
        .size()
        .x
        + m.space(space::LG) * 2.0
}

fn header_places(
    ui: &egui::Ui,
    header: Rect,
    title_left: f32,
    m: Metrics,
    versions: &[String],
    chosen: usize,
) -> Header {
    let pad = m.space(space::LG);
    let control = m.px(size::CONTROL);
    let mid = header.center().y;
    let dots = Rect::from_min_size(
        Pos2::new(header.right() - pad - control, mid - control / 2.0),
        Vec2::splat(control),
    );
    let chip = m.px(CHIP_H);
    let plus = Rect::from_min_size(
        Pos2::new(dots.left() - m.space(space::LG) - chip, mid - chip / 2.0),
        Vec2::splat(chip),
    );
    let gap = m.space(space::SM);
    let floor = title_left + m.px(NAMES_MIN_W);
    // Versions that fit from the first; the chosen one always shows, in the last place.
    let widths: Vec<f32> = versions.iter().map(|v| pill_width(ui, m, v)).collect();
    let room = (plus.left() - gap - floor).max(0.0);
    let mut shown: Vec<usize> = Vec::new();
    let mut used = 0.0;
    for (index, width) in widths.iter().enumerate() {
        if used + width + gap > room {
            break;
        }
        used += width + gap;
        shown.push(index);
    }
    if !shown.contains(&chosen) && chosen < versions.len() {
        while !shown.is_empty() && used + widths[chosen] + gap > room {
            if let Some(last) = shown.pop() {
                used -= widths[last] + gap;
            }
        }
        shown.push(chosen);
    }
    let mut x = plus.left() - gap;
    let mut pills = Vec::with_capacity(shown.len());
    for &index in shown.iter().rev() {
        let width = widths[index];
        let rect = Rect::from_min_size(
            Pos2::new(x - width, mid - chip / 2.0),
            Vec2::new(width, chip),
        );
        pills.push((index, rect));
        x = rect.left() - gap;
    }
    pills.reverse();
    let names = Rect::from_min_max(
        Pos2::new(title_left, header.top()),
        Pos2::new((x - m.space(space::MD)).max(title_left), header.bottom()),
    );
    Header {
        names,
        pills,
        plus,
        dots,
    }
}

/// Draws the page into the frame's header, body and foot. `title_left` is where the frame left
/// room for the title.
pub(super) fn show(
    ui: &mut egui::Ui,
    parts: super::page::Parts,
    title_left: f32,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let mut out = Out::default();
    header(ui, parts.header, title_left, metrics, tr, state, &mut out);
    foot(ui, parts.foot, metrics, tr, state, &mut out);
    body(ui, parts.body, metrics, tr, state, &mut out);
    out
}

/// The whole page in `rect`, frame included: for the design screens.
#[cfg(feature = "design")]
pub(crate) fn design(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Out {
    let framed = super::page::frame_editing(
        ui,
        rect,
        metrics,
        tr,
        super::page::Page::Song,
        state.can_undo,
        "",
    );
    let mut out = show(ui, framed.parts, framed.title_left, metrics, tr, state);
    if framed.undo {
        out.intents.push(Intent::Undo);
    }
    out
}

/// Which name is being typed, kept by the view while the boxes are open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NameField {
    Title,
    Artist,
}

#[derive(Clone, Copy, Debug)]
struct NameEdit {
    field: NameField,
    /// The frame the boxes opened: the chosen one takes the focus.
    fresh: bool,
}

fn header(
    ui: &mut egui::Ui,
    rect: Rect,
    title_left: f32,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    let places = header_places(ui, rect, title_left, m, state.versions, state.version);
    names(ui, places.names, m, tr, state, out);
    for &(index, pill) in &places.pills {
        let response = ui.interact(
            pill,
            ui.scope_id().with(("song-version", index)),
            Sense::click(),
        );
        patmos_kit::name_button(&response, &state.versions[index]);
        chip(
            ui,
            pill,
            m,
            &state.versions[index],
            index == state.version,
            response.hovered(),
        );
        if response.clicked() && index != state.version {
            out.intents.push(Intent::Version(index));
        }
        out.controls.push((Control::Version(index), pill));
    }
    let response = ui
        .interact(
            places.plus,
            ui.scope_id().with("song-version-add"),
            Sense::click(),
        )
        .tooltip(tr.t("song-page-add-version"));
    patmos_kit::name_button(&response, tr.t("song-page-add-version"));
    chip(ui, places.plus, m, "+", false, response.hovered());
    if response.clicked() {
        out.intents.push(Intent::AddVersion);
    }
    out.controls.push((Control::AddVersion, places.plus));
    let more = tr.t("song-page-more");
    let mut at = place(ui, places.dots, "song-page-dots");
    let clicked = IconButton::new(Icon::Dots, &more)
        .variant(Variant::Ghost)
        .show(&mut at, m, "song-page-dots")
        .intent
        .is_some();
    out.controls.push((Control::Dots, places.dots));
    let popup = egui::Popup::new(
        ui.scope_id().with("song-page-menu"),
        ui.ctx().clone(),
        places.dots,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_END)
    .gap(m.space(space::XS))
    .open_memory(clicked.then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let rename = tr.t("song-page-rename-version");
    let delete = tr.t("song-page-delete-version");
    let compare = state.can_compare.then(|| tr.t("compare-open"));
    let only = state.versions.len() <= 1;
    let mut picked = None;
    let _ = patmos_kit::Menu::new(MENU_W).show(popup, m, &theme, |body| {
        if body.item(&rename).show().intent.is_some() {
            picked = Some(Intent::RenameVersion);
            body.close();
        }
        if body
            .item(&delete)
            .enabled(!only)
            .danger(true)
            .show()
            .intent
            .is_some()
        {
            picked = Some(Intent::DeleteVersion);
            body.close();
        }
        if let Some(compare) = &compare
            && body.item(compare).show().intent.is_some()
        {
            picked = Some(Intent::Compare);
            body.close();
        }
    });
    out.intents.extend(picked);
}

/// The title and the author: painted, or two boxes while they are typed.
fn names(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    out.controls.push((Control::Names, rect));
    if rect.width() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    let key = ui.scope_id().with("song-names-edit");
    let editing: Option<NameEdit> = ui.data(|data| data.get_temp(key));
    let control = m.px(size::CONTROL);
    let band = Rect::from_min_max(
        Pos2::new(rect.left(), rect.center().y - control / 2.0),
        Pos2::new(rect.right(), rect.center().y + control / 2.0),
    );
    if let Some(edit) = editing {
        let split = band.left() + band.width() * TITLE_EDIT_SHARE;
        let title_box = Rect::from_min_max(
            band.min,
            Pos2::new(split - m.space(space::XS), band.bottom()),
        );
        let artist_box =
            Rect::from_min_max(Pos2::new(split + m.space(space::XS), band.top()), band.max);
        let mut focused = false;
        for (field, place_rect, value) in [
            (NameField::Title, title_box, state.title),
            (NameField::Artist, artist_box, state.artist),
        ] {
            let mut text = value.to_owned();
            let mut child = place(ui, place_rect, ("song-name", field == NameField::Title));
            let (response, raw) = patmos_kit::captioned(
                &mut child,
                &tr.t(match field {
                    NameField::Title => "new-song-title-field",
                    NameField::Artist => "new-song-artist-field",
                }),
                |at| {
                    patmos_kit::edit_raw(
                        at,
                        m,
                        place_rect,
                        TextInput {
                            text: &mut text,
                            hint: "",
                            enabled: true,
                            on: false,
                            width: place_rect.width() / m.scale,
                            password: false,
                            number: false,
                            focus: edit.fresh && edit.field == field,
                            select_all: false,
                            invalid: false,
                        },
                    )
                },
            );
            focused |= raw.has_focus();
            if response.intent == Some(TextIntent::Changed) {
                out.intents.push(match field {
                    NameField::Title => Intent::Title(text),
                    NameField::Artist => Intent::Artist(text),
                });
            }
        }
        ui.data_mut(|data| {
            if edit.fresh {
                data.insert_temp(
                    key,
                    NameEdit {
                        fresh: false,
                        ..edit
                    },
                );
            } else if !focused {
                data.remove::<NameEdit>(key);
            }
        });
        return;
    }
    let response = ui.interact(rect, ui.scope_id().with("song-names"), Sense::click());
    patmos_kit::name_button(&response, format!("{} {}", state.title, state.artist));
    let title_font = m.strong(TextRole::Title);
    let title = patmos_kit::ellipsize(ui, state.title, title_font.clone(), rect.width() * 0.7);
    let title_w = ui
        .painter()
        .layout_no_wrap(title.clone(), title_font.clone(), theme.text.primary)
        .size()
        .x;
    let painter = ui.painter_at(rect);
    let galley = painter.layout_no_wrap(title, title_font, theme.text.primary);
    painter.galley(
        Align2::LEFT_CENTER
            .anchor_size(rect.left_center(), galley.size())
            .min,
        galley,
        theme.text.primary,
    );
    let pencil_w = patmos_kit::icon_size(m);
    let x = rect.left() + title_w + m.space(space::MD);
    let author_room = rect.right() - x - pencil_w - m.space(space::SM);
    let author_font = m.font(TextRole::Body);
    let author = patmos_kit::ellipsize(ui, state.artist, author_font.clone(), author_room);
    let author_w = if author.is_empty() {
        0.0
    } else {
        let galley = painter.layout_no_wrap(author, author_font, theme.text.soft);
        let width = galley.size().x;
        painter.galley(
            Align2::LEFT_CENTER
                .anchor_size(Pos2::new(x, rect.center().y), galley.size())
                .min,
            galley,
            theme.text.soft,
        );
        width + m.space(space::SM)
    };
    let pencil = Rect::from_min_size(
        Pos2::new(x + author_w, rect.center().y - pencil_w / 2.0),
        Vec2::splat(pencil_w),
    );
    if pencil.right() <= rect.right() {
        let ink = if response.hovered() {
            theme.text.soft
        } else {
            theme.text.muted
        };
        patmos_kit::paint_icon(ui, pencil, Icon::Pencil, m, ink);
    }
    if response.clicked() {
        let at = response
            .interact_pointer_pos()
            .map_or(rect.left(), |pos| pos.x);
        let field = if at < rect.left() + title_w + m.space(space::XS) {
            NameField::Title
        } else {
            NameField::Artist
        };
        ui.data_mut(|data| data.insert_temp(key, NameEdit { field, fresh: true }));
        ui.ctx().request_repaint();
    }
}

/// A version pill or the "+" pill. Only its colours follow the state.
pub(super) fn chip(
    ui: &egui::Ui,
    rect: Rect,
    m: Metrics,
    label: &str,
    chosen: bool,
    hovered: bool,
) {
    let theme = ui.theme();
    let (fill, border, ink, font) = if chosen {
        (
            theme.accent.bg,
            theme.accent.base,
            theme.text.primary,
            m.strong(TextRole::Small),
        )
    } else {
        (
            if hovered {
                theme.surface.hover
            } else {
                theme.surface.control
            },
            theme.border.control,
            if hovered {
                theme.text.primary
            } else {
                theme.text.soft
            },
            m.font(TextRole::Small),
        )
    };
    ui.painter().rect(
        rect,
        m.radius(radius::FULL),
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    patmos_kit::paint_text(ui, rect, label, font, ink, Align2::CENTER_CENTER);
}

fn foot(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    let pad = m.space(space::LG);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    let control = m.px(size::CONTROL);
    let pronto = Rect::from_min_size(
        Pos2::new(
            inner.right() - m.px(PRONTO_W),
            rect.center().y - control / 2.0,
        ),
        Vec2::new(m.px(PRONTO_W), control),
    );
    let status = Rect::from_min_max(inner.min, Pos2::new(pronto.left() - pad, inner.bottom()));
    let font = m.font(TextRole::Small);
    let line = patmos_kit::ellipsize(ui, state.status, font.clone(), status.width());
    let ink = if state.problem {
        theme.tones.danger.fill
    } else {
        theme.text.muted
    };
    // On air the tag takes the place of "Salvo"; a problem still says why.
    if state.on_air && !state.problem {
        super::page::air_tag(ui, status, m, &tr.t("on-air-edit"));
    } else {
        patmos_kit::paint_text(ui, status, &line, font, ink, Align2::LEFT_CENTER);
    }
    out.controls.push((Control::Status, status));
    let label = tr.t("song-page-done");
    let mut at = place(ui, pronto, "song-page-done");
    if Button::new(&label)
        .variant(Variant::Default)
        .key("Esc")
        .width(Width::Fixed(PRONTO_W))
        .show(&mut at, m, "song-page-done")
        .intent
        .is_some()
    {
        out.intents.push(Intent::Done);
    }
    out.controls.push((Control::Done, pronto));
}

fn body(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let pad = m.space(space::LG);
    let rest = rect.shrink2(Vec2::new(pad, pad));
    if rest.width() <= 0.0 || rest.height() <= 0.0 {
        return;
    }
    let lyrics_w = (rest.width() * LYRICS_SHARE).min(m.px(LYRICS_MAX_W));
    let left = Rect::from_min_size(rest.min, Vec2::new(lyrics_w, rest.height()));
    let right = Rect::from_min_max(
        Pos2::new(left.right() + m.space(space::XL), rest.top()),
        rest.max,
    );
    lyrics(ui, left, m, tr, state, out);
    if right.width() <= 0.0 {
        return;
    }
    let mut cut = Cut::new(right);
    if ARRANGEMENT {
        caption(
            ui,
            cut.top(m.px(size::CAPTION_H)),
            m,
            &tr.t("song-page-arrangement"),
        );
        let _ = cut.top(m.space(space::XS));
        if let Some(scope) = state.scope {
            scope_row(ui, cut.top(m.px(size::CONTROL)), m, tr, scope, out);
            let _ = cut.top(m.space(space::SM));
        }
        let used = arrangement(ui, cut.rest(), m, tr, state, out);
        let _ = cut.top(used + m.space(space::LG));
    }
    let count = tr.t_args("song-page-slides", &[("n", state.slides.len().to_string())]);
    caption(ui, cut.top(m.px(size::CAPTION_H)), m, &count);
    let _ = cut.top(m.space(space::XS));
    let placed = slide_grid(
        ui,
        cut.rest(),
        m,
        "song-page-slides",
        state.slides,
        state.look,
        &tr.t("slide-too-long"),
        state.chosen,
        None,
        4,
    );
    out.controls.extend(
        placed
            .into_iter()
            .enumerate()
            .map(|(index, rect)| (Control::Slide(index), rect)),
    );
}

/// `[…]` lines read as section names, so they are painted quieter.
fn section_line(line: &str) -> bool {
    let line = line.trim();
    line.len() >= 2 && line.starts_with('[') && line.ends_with(']')
}

fn lyrics(ui: &mut egui::Ui, rect: Rect, m: Metrics, tr: &Tr, state: &State<'_>, out: &mut Out) {
    let mut cut = Cut::new(rect);
    let split = cut.bottom(m.px(size::CONTROL));
    let _ = cut.bottom(m.space(space::MD));
    let area = cut.rest();
    let mut text = state.text.to_owned();
    let hint = tr.t("song-page-lyrics-hint");
    let mut child = place(ui, area, "song-page-lyrics");
    let written = text.clone();
    let response = super::text_find::show(
        &mut child,
        super::page::Page::Song,
        area,
        m,
        tr,
        &written,
        |ui, found| {
            patmos_kit::area_in(
                ui,
                m,
                area,
                TextArea {
                    text: &mut text,
                    hint: &hint,
                    enabled: true,
                    min_rows: 1,
                    focus: false,
                    invalid: false,
                    muted_line: Some(section_line),
                    tags: &[],
                    found,
                },
            )
        },
    );
    if response.intent == Some(TextIntent::Changed) {
        out.intents.push(Intent::Text(text));
    }
    out.controls.push((Control::Lyrics, area));
    let labels = split_labels(tr);
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut at = place(ui, split, "song-page-split");
    let chosen = patmos_kit::segmented(
        &mut at,
        m,
        "song-page-split",
        Segmented {
            labels: &labels,
            selected: split_of(state.lines),
            enabled: true,
            width: split.width() / m.scale,
        },
    )
    .intent;
    if let Some(SegmentIntent::Select(index)) = chosen
        && let Some(&lines) = SPLITS.get(index)
        && lines != state.lines
    {
        out.intents.push(Intent::Lines(lines));
    }
    out.controls.push((Control::Split, split));
}

pub(super) fn caption(ui: &egui::Ui, rect: Rect, m: Metrics, text: &str) {
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        m.strong(TextRole::Caption),
        ui.theme().text.muted,
        Align2::LEFT_CENTER,
    );
}

/// The arrangement rows and "+ Adicionar seção". Returns the height used.
fn arrangement(
    ui: &mut egui::Ui,
    area: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) -> f32 {
    let h = m.px(ARR_ROW_H);
    let pitch = h + m.space(space::XXS);
    let rows = state.rows.len();
    let full = pitch * rows as f32 + h;
    let height = full
        .min(area.height() * ARR_MAX_SHARE)
        .max(h.min(area.height()));
    let list = Rect::from_min_size(area.min, Vec2::new(area.width(), height));
    let mut child = place(ui, list, "song-page-arrangement");
    child.set_clip_rect(list.intersect(ui.clip_rect()));
    patmos_kit::scroll_y(&mut child, "song-page-arrangement", |ui| {
        let (content, _) = ui.allocate_exact_size(Vec2::new(list.width(), full), Sense::hover());
        rows_in(ui, content, list, m, tr, state, out);
    });
    height
}

fn rows_in(
    ui: &mut egui::Ui,
    content: Rect,
    list: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let theme = ui.theme();
    let h = m.px(ARR_ROW_H);
    let pitch = h + m.space(space::XXS);
    let pointer = ui.input(|input| input.pointer.latest_pos());
    let mut dragging = None;
    let arrow_list = egui::Id::unique("song-page-arrows");
    let scope = ui.scope_id();
    let moved = arrows::moved(ui, arrow_list, state.rows.len(), 1, |at| {
        scope.with(("song-page-row", at))
    });
    // Choosing the chosen row again would let go of it.
    if let Some(moved) = moved.filter(|moved| state.chosen != Some(moved.to)) {
        out.intents.push(Intent::Choose(moved.to));
    }
    for (index, row) in state.rows.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(content.left(), content.top() + pitch * index as f32),
            Vec2::new(content.width(), h),
        );
        let response = ui.interact(
            rect,
            ui.scope_id().with(("song-page-row", index)),
            Sense::click_and_drag(),
        );
        patmos_kit::name_button(&response, format!("{} {}", row.name, row.first));
        arrows::row(arrow_list, index, 1, &response);
        if moved.is_some_and(|moved| moved.to == index) {
            arrows::reveal(ui, rect);
        }
        if response.clicked() {
            out.intents.push(Intent::Choose(index));
        }
        if response.dragged() {
            dragging = Some(index);
        }
        if response.drag_stopped()
            && let Some(pos) = pointer
        {
            match drop_of(
                pos,
                list,
                content.top(),
                pitch,
                state.rows.len(),
                index,
                m.px(DROP_OUT),
            ) {
                Drop::Move { from, to } => out.intents.push(Intent::Move { from, to }),
                Drop::Remove(from) => out.intents.push(Intent::Remove(from)),
                Drop::Stay => {}
            }
        }
        let on = state.chosen == Some(index);
        let leaving = response.dragged()
            && pointer.is_some_and(|pos| !list.expand(m.px(DROP_OUT)).contains(pos));
        let (fill, border) = if leaving {
            (theme.surface.card, theme.tones.danger.fill)
        } else if on {
            (theme.accent.bg, theme.accent.base)
        } else if response.hovered() || response.dragged() {
            (theme.surface.hover, theme.border.control)
        } else {
            (theme.surface.control, theme.border.subtle)
        };
        ui.painter().rect(
            rect,
            m.radius(radius::MD),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        let grip_x = rect.left() + m.space(space::MD);
        for dot_row in 0..3 {
            for col in 0..2 {
                ui.painter().circle_filled(
                    Pos2::new(
                        grip_x + col as f32 * m.px(GRIP_GAP),
                        rect.center().y + (dot_row as f32 - 1.0) * m.px(GRIP_GAP),
                    ),
                    m.px(GRIP_DOT),
                    theme.text.muted,
                );
            }
        }
        let text = Rect::from_min_max(
            Pos2::new(grip_x + m.px(GRIP_GAP) + m.space(space::MD), rect.top()),
            Pos2::new(rect.right() - m.space(space::MD), rect.bottom()),
        );
        let name_w = m.px(ARR_NAME_W);
        let name_rect = Rect::from_min_size(text.min, Vec2::new(name_w, text.height()));
        let name = patmos_kit::ellipsize(
            ui,
            &row.name,
            m.strong(TextRole::Small),
            name_w - m.space(space::XS),
        );
        patmos_kit::paint_text(
            ui,
            name_rect,
            &name,
            m.strong(TextRole::Small),
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
        let first_rect = Rect::from_min_max(Pos2::new(text.left() + name_w, text.top()), text.max);
        let first =
            patmos_kit::ellipsize(ui, &row.first, m.font(TextRole::Small), first_rect.width());
        patmos_kit::paint_text(
            ui,
            first_rect,
            &first,
            m.font(TextRole::Small),
            if on {
                theme.text.soft
            } else {
                theme.text.muted
            },
            Align2::LEFT_CENTER,
        );
        arrows::ring(ui, rect, m, m.radius(radius::MD), &response);
        out.controls.push((Control::Row(index), rect));
    }
    // Where the dragged row would land: a line between rows.
    if let (Some(from), Some(pos)) = (dragging, pointer)
        && let Drop::Move { to, .. } = drop_of(
            pos,
            list,
            content.top(),
            pitch,
            state.rows.len(),
            from,
            m.px(DROP_OUT),
        )
    {
        let slot = if to > from { to + 1 } else { to };
        let y = content.top() + pitch * slot as f32 - m.space(space::XXS) / 2.0;
        ui.painter()
            .hline(content.x_range(), y, Stroke::new(2.0, theme.accent.base));
    }
    let add = Rect::from_min_size(
        Pos2::new(
            content.left(),
            content.top() + pitch * state.rows.len() as f32,
        ),
        Vec2::new(content.width(), h),
    );
    add_section(ui, add, m, tr, state, out);
}

/// "+ Adicionar seção": a menu of the lyrics' sections and an instrumental.
fn add_section(
    ui: &mut egui::Ui,
    rect: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Out,
) {
    let theme = ui.theme();
    let label = tr.t("song-page-add-section");
    let width = ui
        .painter()
        .layout_no_wrap(label.clone(), m.font(TextRole::Small), theme.accent.light)
        .size()
        .x;
    let hit = Rect::from_min_size(
        rect.min,
        Vec2::new(
            (width + m.space(space::MD) * 2.0).min(rect.width()),
            rect.height(),
        ),
    );
    let response = ui.interact(
        hit,
        ui.scope_id().with("song-page-add-section"),
        Sense::click(),
    );
    patmos_kit::name_button(&response, &label);
    let ink = if response.hovered() {
        theme.accent.base
    } else {
        theme.accent.light
    };
    patmos_kit::paint_text(
        ui,
        hit.shrink2(Vec2::new(m.space(space::MD), 0.0)),
        &label,
        m.font(TextRole::Small),
        ink,
        Align2::LEFT_CENTER,
    );
    out.controls.push((Control::AddSection, hit));
    let popup = egui::Popup::new(
        ui.scope_id().with("song-page-add-menu"),
        ui.ctx().clone(),
        hit,
        ui.layer_id(),
    )
    .align(egui::RectAlign::BOTTOM_START)
    .gap(m.space(space::XS))
    .open_memory(response.clicked().then_some(egui::SetOpenCommand::Toggle))
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    let mut picked = None;
    let _ = patmos_kit::Menu::new(ADD_MENU_W).show(popup, m, &theme, |body| {
        for (index, name) in state.sections.iter().enumerate() {
            if body.item(name).show().intent.is_some() {
                picked = Some(Intent::AddSection(index));
                body.close();
            }
        }
    });
    out.intents.extend(picked);
}

/// How the slides of a song will look: its look and the output's size in pixels.
#[derive(Clone, Debug)]
pub(crate) struct SlideLook {
    pub template: patmos_core::Template,
    pub frame: [u32; 2],
}

impl Default for SlideLook {
    fn default() -> Self {
        Self {
            template: patmos_core::Template::standard(),
            frame: [1920, 1080],
        }
    }
}

#[cfg(any(test, feature = "design"))]
impl SlideLook {
    /// "Padrão" on a full HD output, for the drafts and the tests.
    pub(crate) fn sample() -> &'static Self {
        static SAMPLE: std::sync::OnceLock<SlideLook> = std::sync::OnceLock::new();
        SAMPLE.get_or_init(Self::default)
    }
}

/// The slides, two to four across; the chosen step's are outlined. The grid scrolls. Returns
/// each slide's rectangle. `found` is one slide to outline, and whether to scroll to it now.
#[allow(clippy::too_many_arguments)]
pub(super) fn slide_grid(
    ui: &mut egui::Ui,
    area: Rect,
    m: Metrics,
    id: &str,
    slides: &[Slide],
    look: &SlideLook,
    too_long: &str,
    chosen: Option<usize>,
    found: Option<(usize, bool)>,
    most: usize,
) -> Vec<Rect> {
    let mut placed = Vec::with_capacity(slides.len());
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return placed;
    }
    let gap = m.space(space::MD);
    // As many as keep the letters of the real slide readable.
    let across = ((area.width() + gap) / (m.px(SLIDE_MIN_W) + gap)) as usize;
    let across = across.clamp(2, 4).min(most.max(1));
    // The scroll bar's room is kept, so it never covers the last column.
    let bar = ui.spacing().scroll.allocated_width();
    let w = (area.width() - bar - gap * (across as f32 - 1.0)).max(0.0) / across as f32;
    let h = m.px(SLIDE_CAPTION_H) + w * 9.0 / 16.0;
    let rows = slides.len().div_ceil(across);
    let full = (h + gap) * rows as f32;
    let mut child = place(ui, area, id);
    child.set_clip_rect(area.intersect(ui.clip_rect()));
    patmos_kit::scroll_y(&mut child, id, |ui| {
        let (content, _) = ui.allocate_exact_size(Vec2::new(area.width(), full), Sense::hover());
        let clip = ui.clip_rect();
        for (index, slide) in slides.iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(
                    content.left() + (index % across) as f32 * (w + gap),
                    content.top() + (index / across) as f32 * (h + gap),
                ),
                Vec2::new(w, h),
            );
            placed.push(rect);
            if found == Some((index, true)) {
                ui.scroll_to_rect(rect, Some(Align::Center));
            }
            if !clip.intersects(rect) {
                continue;
            }
            let outlined =
                chosen == Some(slide.row) || found.is_some_and(|(found, _)| found == index);
            paint_slide(ui, rect, m, slide, look, too_long, outlined);
        }
    });
    placed
}

/// One slide as it will look, with "n · Seção" over it, and a warning beside it when the
/// text is too much for the look.
fn paint_slide(
    ui: &egui::Ui,
    rect: Rect,
    m: Metrics,
    slide: &Slide,
    look: &SlideLook,
    too_long: &str,
    outlined: bool,
) {
    let theme = ui.theme();
    let cap = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(SLIDE_CAPTION_H)));
    // The warning's place is kept, so the caption is the same with and without it.
    let mark = Rect::from_min_max(
        Pos2::new(cap.right() - cap.height(), cap.top()),
        cap.right_bottom(),
    );
    let caption = patmos_kit::ellipsize(
        ui,
        &slide.caption,
        m.strong(TextRole::Caption),
        mark.left() - cap.left(),
    );
    patmos_kit::paint_text(
        ui,
        cap,
        &caption,
        m.strong(TextRole::Caption),
        if outlined {
            theme.accent.light
        } else {
            theme.text.muted
        },
        Align2::LEFT_CENTER,
    );
    let pic = Rect::from_min_max(Pos2::new(rect.left(), cap.bottom()), rect.max);
    ui.painter()
        .rect_filled(pic, m.radius(radius::SM), theme.surface.backdrop);
    let [wide, high] = look.frame.map(|side| side.max(1) as f32);
    let scale = (pic.width() / wide).min(pic.height() / high);
    let screen = Rect::from_center_size(pic.center(), Vec2::new(wide, high) * scale);
    let shrunk = crate::output::paint_slide_scaled(
        &ui.painter_at(screen),
        screen,
        &slide.text,
        &look.template,
        look.frame,
    );
    ui.painter().rect_stroke(
        pic,
        m.radius(radius::SM),
        Stroke::new(
            if outlined { 2.0 } else { 1.0 },
            if outlined {
                theme.accent.base
            } else {
                theme.border.subtle
            },
        ),
        StrokeKind::Inside,
    );
    if shrunk {
        patmos_kit::paint_icon(ui, mark, Icon::Warning, m, theme.emphasis);
        ui.interact(
            mark,
            ui.scope_id().with(("too-long", &slide.caption)),
            Sense::hover(),
        )
        .tooltip(too_long);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(state: &State<'_>) -> Vec<(Control, Rect)> {
        let ctx = egui::Context::default();
        let tr = Tr::new("pt-BR");
        let screen = Vec2::new(1920.0, 1080.0);
        let rect = Rect::from_min_size(Pos2::new(320.0, 36.0), Vec2::new(1216.0, 1010.0));
        let mut out = None;
        // Two frames: the first one lays fonts out.
        for _ in 0..2 {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                    ..Default::default()
                },
                |ui| {
                    let metrics =
                        super::super::window_metrics(screen, super::super::SizeChoice::Auto);
                    let parts = super::super::page::parts(rect, metrics, true);
                    out = Some(show(ui, parts, rect.left() + 120.0, metrics, &tr, state).controls);
                },
            )
            .drop_without_applying_deltas();
        }
        out.expect("a frame")
    }

    #[test]
    fn what_the_page_shows_never_moves_a_control() {
        let versions = ["Original".to_owned(), "Acústica".to_owned()];
        let rows = vec![
            Row {
                name: "Verso 1".into(),
                first: "O vento abre a porta".into(),
            },
            Row {
                name: "Refrão".into(),
                first: "Canta, casa, canta".into(),
            },
        ];
        let slides = vec![
            Slide {
                caption: "1 · Verso 1".into(),
                text: "O vento abre a porta".into(),
                row: 0,
            },
            Slide {
                caption: "2 · Refrão".into(),
                text: "Canta, casa, canta".into(),
                row: 1,
            },
        ];
        let sections = ["Verso 1".to_owned(), "Refrão".to_owned()];
        let calm = State {
            scope: Some(Scope {
                here: false,
                own: false,
            }),
            can_compare: false,
            can_undo: true,
            title: "Casa aberta",
            artist: "Banda do Pátio",
            versions: &versions,
            version: 0,
            text: "[Verso 1]\nO vento abre a porta\n\n[Refrão]\nCanta, casa, canta",
            lines: 2,
            rows: &rows,
            chosen: None,
            sections: &sections,
            slides: &slides,
            look: SlideLook::sample(),
            status: "Alterações salvas",
            problem: false,
            on_air: false,
        };
        let busy = State {
            scope: Some(Scope {
                here: true,
                own: true,
            }),
            version: 1,
            text: "[Verso 1]\nO vento",
            lines: 4,
            chosen: Some(1),
            status: "Não salvo: a música precisa de um título com bem mais palavras",
            problem: true,
            on_air: true,
            ..calm
        };
        assert_eq!(render(&calm), render(&busy));
    }

    fn list() -> Rect {
        Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(300.0, 200.0))
    }

    #[test]
    fn a_row_dropped_lower_moves_down_and_one_dropped_out_leaves() {
        // Rows every 30 from y 100: row 0 at 100, row 1 at 130, row 2 at 160.
        let at = |y: f32| Pos2::new(200.0, y);
        assert_eq!(
            drop_of(at(168.0), list(), 100.0, 30.0, 3, 0, 24.0),
            Drop::Move { from: 0, to: 1 }
        );
        assert_eq!(
            drop_of(at(195.0), list(), 100.0, 30.0, 3, 0, 24.0),
            Drop::Move { from: 0, to: 2 }
        );
        assert_eq!(
            drop_of(at(100.0), list(), 100.0, 30.0, 3, 2, 24.0),
            Drop::Move { from: 2, to: 0 }
        );
        assert_eq!(
            drop_of(at(112.0), list(), 100.0, 30.0, 3, 0, 24.0),
            Drop::Stay
        );
        assert_eq!(
            drop_of(Pos2::new(600.0, 150.0), list(), 100.0, 30.0, 3, 1, 24.0),
            Drop::Remove(1)
        );
        // Just outside the list still counts as inside.
        assert_eq!(
            drop_of(Pos2::new(410.0, 150.0), list(), 100.0, 30.0, 3, 1, 24.0),
            Drop::Stay
        );
    }

    #[test]
    fn the_split_buttons_mean_a_stanza_and_one_to_four_lines() {
        assert_eq!(split_of(0), 0);
        assert_eq!(split_of(1), 1);
        assert_eq!(split_of(2), 2);
        assert_eq!(split_of(4), 4);
        assert_eq!(split_of(5), usize::MAX);
    }
}
