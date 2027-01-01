//! "Editar" on a picture or a video (ticket 16-08): the preview, and beside it the name, how it
//! fits the screen, its collections and what can be made from it. It saves by itself.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Vec2};
use patmos_core::Encaixe;
use patmos_kit::{
    self, Button, Metrics, TextInput, TextIntent, TextRole, ThemeExt, Variant, Width, place,
    radius, size, space,
};

use crate::i18n::Tr;

const PANE_W: f32 = 400.0;
const PANE_SMALL_W: f32 = 264.0;
/// Under this width of the page, at scale 1, the pane is the small one.
const WIDE: f32 = 900.0;
const SCREEN: [f32; 2] = [1920.0, 1080.0];

/// The ways of "Encaixe na tela", with their words.
pub(super) const FITS: [(Encaixe, &str); 4] = [
    (Encaixe::Fit, "encaixe-fit"),
    (Encaixe::Fill, "encaixe-fill"),
    (Encaixe::Stretch, "encaixe-stretch"),
    (Encaixe::Original, "encaixe-original"),
];

pub(crate) struct State<'a> {
    /// The name as it is stored, for the header.
    pub title: &'a str,
    /// What the name box holds.
    pub name: &'a str,
    /// The file's thumbnail; `None` while it is painted.
    pub still: Option<&'a egui::TextureHandle>,
    pub pixels: Option<[u32; 2]>,
    pub encaixe: Encaixe,
    /// Each collection, and whether the file is in it.
    pub collections: &'a [(String, bool)],
    pub video: bool,
    pub on_air: bool,
    /// The section a new item goes to, when one is chosen.
    pub section: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Intent {
    Name(String),
    /// Enter, or the name box lost the keyboard.
    NameDone,
    Encaixe(Encaixe),
    Collection(usize),
    /// "+ Nova": a collection with this file in it.
    NewCollection,
    MakeSlides,
    MakeLyrics,
    UseBackground,
    Add,
}

pub(crate) struct Painted {
    pub intents: Vec<Intent>,
}

pub(crate) fn show(
    ui: &mut egui::Ui,
    body: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Painted {
    let mut out = Vec::new();
    let area = body.shrink(m.space(space::LG));
    let wide = body.width() / m.scale >= WIDE;
    let pane_w = m.px(if wide { PANE_W } else { PANE_SMALL_W });
    let pane = Rect::from_min_max(Pos2::new(area.right() - pane_w, area.top()), area.max);
    let left = Rect::from_min_max(
        area.min,
        Pos2::new(pane.left() - m.space(space::LG), area.bottom()),
    );
    preview(
        ui,
        left,
        m,
        tr,
        (state.still, state.pixels, state.encaixe),
        state.on_air,
    );
    tools(ui, pane, m, tr, state, &mut out);
    Painted { intents: out }
}

/// Where the picture is drawn on the screen `screen`, and the part of it that shows.
fn placed(screen: Rect, pixels: [f32; 2], encaixe: Encaixe) -> (Rect, Rect) {
    let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let [w, h] = pixels.map(|side| side.max(1.0));
    let fit = (screen.width() / w).min(screen.height() / h);
    let centred = |size: Vec2| Rect::from_center_size(screen.center(), size);
    match encaixe {
        Encaixe::Stretch => (screen, whole),
        Encaixe::Fit => (centred(Vec2::new(w, h) * fit), whole),
        Encaixe::Fill => {
            let fill = (screen.width() / w).max(screen.height() / h);
            let cut = Vec2::new(screen.width() / (w * fill), screen.height() / (h * fill));
            (screen, Rect::from_center_size(Pos2::new(0.5, 0.5), cut))
        }
        Encaixe::Original => {
            let size = Vec2::new(w, h) * (screen.width() / SCREEN[0]);
            let shown = size.min(screen.size());
            let cut = Vec2::new(shown.x / size.x, shown.y / size.y);
            (
                centred(shown),
                Rect::from_center_size(Pos2::new(0.5, 0.5), cut),
            )
        }
    }
}

/// The church screen as it would show the file, and the words that say it does not change.
pub(super) fn preview(
    ui: &egui::Ui,
    area: Rect,
    m: Metrics,
    tr: &Tr,
    (still, pixels, encaixe): (Option<&egui::TextureHandle>, Option<[u32; 2]>, Encaixe),
    on_air: bool,
) {
    let help = m.px(size::HELP_H);
    let gap = m.space(space::SM);
    let width = area
        .width()
        .min((area.height() - help - gap) * SCREEN[0] / SCREEN[1])
        .max(0.0);
    let screen = Rect::from_min_size(area.min, Vec2::new(width, width * SCREEN[1] / SCREEN[0]));
    let corner = CornerRadius::same(m.radius(radius::MD));
    ui.painter().rect_filled(screen, corner, Color32::BLACK);
    if let Some(still) = still {
        let [w, h] = still.resolution();
        let pixels = pixels.unwrap_or([w as u32, h as u32]);
        let (at, cut) = placed(screen, pixels.map(|side| side as f32), encaixe);
        ui.painter().image(still.id(), at, cut, Color32::WHITE);
    }
    let note = Rect::from_min_size(
        Pos2::new(screen.left(), screen.bottom() + gap),
        Vec2::new(screen.width(), help),
    );
    let words = tr.t(if on_air {
        "edit-file-on-air"
    } else {
        "edit-file-preview"
    });
    let font = m.font(TextRole::Small);
    let shown = patmos_kit::ellipsize(ui, &words, font.clone(), note.width());
    let ink = ui.theme().text.soft;
    patmos_kit::paint_text(ui, note, &shown, font, ink, Align2::CENTER_CENTER);
}

pub(super) fn caption(ui: &egui::Ui, inner: Rect, top: &mut f32, m: Metrics, words: &str) {
    *top += m.space(space::MD);
    let at = Rect::from_min_size(
        Pos2::new(inner.left(), *top),
        Vec2::new(inner.width(), m.px(size::CAPTION_H)),
    );
    let font = m.strong(TextRole::Caption);
    let shown = patmos_kit::ellipsize(ui, words, font.clone(), at.width());
    let ink = ui.theme().text.soft;
    patmos_kit::paint_text(ui, at, &shown, font, ink, Align2::LEFT_CENTER);
    *top = at.bottom();
}

/// Buttons side by side, a new line when one does not fit. `top` ends under the last.
#[allow(clippy::too_many_arguments)]
pub(super) fn chips(
    ui: &mut egui::Ui,
    inner: Rect,
    top: &mut f32,
    m: Metrics,
    key: &str,
    labels: &[(&str, bool)],
    floor: f32,
    mut chosen: impl FnMut(usize),
) {
    let gap = m.space(space::SM) * 0.75;
    let height = m.px(size::CONTROL);
    let mut next = Pos2::new(inner.left(), *top);
    for (at, (label, on)) in labels.iter().enumerate() {
        let font = m.font(TextRole::Body);
        let words = ui
            .painter()
            .layout_no_wrap((*label).to_owned(), font, Color32::WHITE)
            .size()
            .x;
        let width = (words + m.space(space::LG) * 2.0).min(inner.width());
        if next.x > inner.left() && next.x + width > inner.right() + 0.5 {
            next = Pos2::new(inner.left(), next.y + height + gap);
        }
        if next.y + height > floor {
            break;
        }
        let place_of = Rect::from_min_size(next, Vec2::new(width, height));
        let id = (key.to_owned(), at);
        let mut child = place(ui, place_of, id.clone());
        if Button::new(label)
            .variant(Variant::Outline)
            .on(*on)
            .width(Width::Fixed(width / m.scale))
            .show(&mut child, m, id)
            .intent
            .is_some()
        {
            chosen(at);
        }
        next.x += width + gap;
        *top = place_of.bottom();
    }
}

fn tools(
    ui: &mut egui::Ui,
    pane: Rect,
    m: Metrics,
    tr: &Tr,
    state: &State<'_>,
    out: &mut Vec<Intent>,
) {
    let theme = ui.theme();
    ui.painter().rect_filled(
        pane,
        CornerRadius::same(m.radius(radius::LG)),
        theme.surface.panel,
    );
    let inner = pane.shrink(m.space(space::MD));
    let control = m.px(size::CONTROL);
    let gap = m.space(space::SM);

    // The actions stand at the foot.
    let add = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - control), inner.max);
    let behind = add.translate(Vec2::new(0.0, -(control + gap)));
    let add_words = match state.section {
        Some(section) => tr.t_args("lib-add-in", &[("section", section.to_owned())]),
        None => tr.t("lib-add-end"),
    };
    for (at, label, variant, asked) in [
        (
            behind,
            tr.t("lib-pane-background"),
            Variant::Outline,
            Intent::UseBackground,
        ),
        (add, add_words, Variant::Default, Intent::Add),
    ] {
        let mut child = place(ui, at, ("edit-file-foot", label.clone()));
        if Button::new(&label)
            .variant(variant)
            .width(Width::Fixed(at.width() / m.scale))
            .show(&mut child, m, ("edit-file-foot", label.clone()))
            .intent
            .is_some()
        {
            out.push(asked);
        }
    }
    let floor = behind.top() - gap;

    let mut top = inner.top() - m.space(space::MD);
    caption(ui, inner, &mut top, m, &tr.t("edit-file-name"));
    let at = Rect::from_min_size(
        Pos2::new(inner.left(), top),
        Vec2::new(inner.width(), control),
    );
    let mut name = state.name.to_owned();
    let mut child = place(ui, at, "edit-file-name");
    let typed = patmos_kit::text_input(
        &mut child,
        m,
        "edit-file-name",
        TextInput {
            text: &mut name,
            hint: "",
            enabled: true,
            on: false,
            width: at.width() / m.scale,
            password: false,
            number: false,
            focus: false,
            select_all: false,
            invalid: false,
        },
    );
    match typed.intent {
        Some(TextIntent::Changed) => out.push(Intent::Name(name)),
        Some(TextIntent::Committed) => {
            out.push(Intent::Name(name));
            out.push(Intent::NameDone);
        }
        None => {}
    }
    top = at.bottom();

    caption(ui, inner, &mut top, m, &tr.t("edit-file-fit"));
    let words: Vec<String> = FITS.iter().map(|(_, id)| tr.t(id)).collect();
    let fits: Vec<(&str, bool)> = FITS
        .iter()
        .zip(&words)
        .map(|((mode, _), word)| (word.as_str(), *mode == state.encaixe))
        .collect();
    chips(
        ui,
        inner,
        &mut top,
        m,
        "edit-file-fit",
        &fits,
        floor,
        |at| {
            out.push(Intent::Encaixe(FITS[at].0));
        },
    );

    caption(ui, inner, &mut top, m, &tr.t("edit-file-collections"));
    let new = tr.t("edit-file-new-collection");
    let mut lists: Vec<(&str, bool)> = state
        .collections
        .iter()
        .map(|(name, inside)| (name.as_str(), *inside))
        .collect();
    lists.push((new.as_str(), false));
    let count = state.collections.len();
    chips(
        ui,
        inner,
        &mut top,
        m,
        "edit-file-list",
        &lists,
        floor,
        |at| {
            out.push(if at == count {
                Intent::NewCollection
            } else {
                Intent::Collection(at)
            });
        },
    );

    caption(ui, inner, &mut top, m, &tr.t("lib-make-from-this"));
    let lyrics = tr.t("lib-from-lyrics");
    let slides = tr.t("lib-from-slides");
    // Only a picture becomes slides.
    let mut makes = vec![(slides.as_str(), false), (lyrics.as_str(), false)];
    if state.video {
        makes.remove(0);
    }
    let video = state.video;
    chips(
        ui,
        inner,
        &mut top,
        m,
        "edit-file-make",
        &makes,
        floor,
        |at| {
            out.push(if at == 0 && !video {
                Intent::MakeSlides
            } else {
                Intent::MakeLyrics
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_encaixe_places_the_picture_on_the_screen() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(192.0, 108.0));
        let square = [100.0, 100.0];
        let (at, cut) = placed(screen, square, Encaixe::Fit);
        assert_eq!((at.width(), at.height(), cut.width()), (108.0, 108.0, 1.0));
        let (at, cut) = placed(screen, square, Encaixe::Fill);
        assert_eq!(at, screen);
        assert!((cut.height() - 0.5625).abs() < 1e-4 && cut.width() == 1.0);
        assert_eq!(placed(screen, square, Encaixe::Stretch).0, screen);
        let (at, _) = placed(screen, square, Encaixe::Original);
        assert_eq!(at.width(), 10.0);
    }
}
