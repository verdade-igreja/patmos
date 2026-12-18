//! Part 04, Monitors and the Fundos strip: today's window in the states that change Programa,
//! Próximo and the strip, for the critique. Not a design: the starting point.
//!
//! The app paints the monitor pictures from the output; here a stand-in is painted in the same
//! rectangles: a grey background when one is on, the lyric in the standard look, black when
//! the output is black. The lyrics and file names are invented.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Vec2};
use patmos_core::Template;
use patmos_kit::{Metrics, TextRole, ThemeExt};

use super::super::view::{
    AutoMark, BackgroundTile, BackgroundsTab, RunSwatch, SizeChoice, window_metrics,
};
use super::Screen;
use super::centre_today::{self, Extra, FRAMES};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "monitors-today",
    states: &[
        "idle",
        "song",
        "black",
        "text-hidden",
        "frozen",
        "auto",
        "auto-waiting",
        "video",
        "announcing",
        "fundos-folded",
        "no-projection",
    ],
    frames: FRAMES,
    draw,
};

const IMAGES: [(&str, &str); 6] = [
    ("Céu de manhã", "Morning sky"),
    ("Montanhas", "Mountains"),
    ("Trigo dourado", "Golden wheat"),
    ("Mar calmo", "Calm sea"),
    ("Luzes da cidade", "City lights"),
    ("Cruz ao entardecer", "Cross at dusk"),
];
const VIDEOS: [(&str, &str); 4] = [
    ("Partículas", "Particles"),
    ("Nuvens lentas", "Slow clouds"),
    ("Ondas de luz", "Light waves"),
    ("Bokeh azul", "Blue bokeh"),
];

/// What the stand-in picture shows.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Shows {
    Nothing,
    Lyric,
    /// The image number on the deck.
    Deck(&'static str),
    Video,
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let en = lang == "en";
    let tr = Tr::new(lang);
    let names = |list: &[(&'static str, &'static str)]| -> Vec<&'static str> {
        list.iter()
            .map(|(pt, e)| if en { *e } else { *pt })
            .collect()
    };
    let videos = state == "video";
    let files = if videos {
        names(&VIDEOS)
    } else {
        names(&IMAGES)
    };
    let tiles: Vec<BackgroundTile<'_>> = files
        .iter()
        .enumerate()
        .map(|(index, name)| BackgroundTile {
            key: index as i64 + 1,
            name,
            swatch: if videos {
                RunSwatch::Film
            } else {
                RunSwatch::Pending
            },
            video: videos,
            pixels: Some([1920, 1080]),
        })
        .collect();
    let (centre_state, shows) = match state {
        "idle" => ("nothing", Shows::Nothing),
        "auto" | "auto-waiting" => ("deck", Shows::Deck("3")),
        "video" => ("video", Shows::Video),
        _ => ("song-quick", Shows::Lyric),
    };
    let extra = Extra {
        black: state == "black",
        hide_text: state == "text-hidden",
        hide_background: false,
        frozen: state == "frozen",
        auto: match state {
            "auto" => AutoMark::Remaining(0.4),
            "auto-waiting" => AutoMark::Waiting,
            _ => AutoMark::Off,
        },
        auto_seconds: (state == "auto").then_some(6),
        announcing: state == "announcing",
        projection: state != "no-projection",
        fundos: state != "fundos-folded",
        tab: if videos {
            BackgroundsTab::Videos
        } else {
            BackgroundsTab::Images
        },
        tiles: &tiles,
        chosen: (state != "idle").then_some(2),
        encaixe: None,
        hidden: false,
        selected: &[],
    };
    let pictures = centre_today::draw_with(ui, centre_state, lang, false, &extra);
    let song = centre_today::song(en);
    let cards = centre_today::cards(&tr, &song, None);
    let lyric = |at: usize| {
        cards
            .get(at)
            .map_or(String::new(), |card| card.text.clone())
    };
    let background = (state != "idle").then(|| files[1]);
    let metrics = window_metrics(ui.ctx().content_rect().size(), SizeChoice::Auto);
    if let Some(rect) = pictures.live {
        let text = (shows == Shows::Lyric && !extra.hide_text).then(|| lyric(1));
        paint_picture(
            ui,
            rect,
            metrics,
            shows,
            background,
            text.as_deref(),
            &extra,
        );
        if extra.announcing {
            paint_announcement(ui, rect, metrics, en);
        }
        let live = shows != Shows::Nothing;
        let caption = if live {
            super::super::right_column::clear_badge(
                &tr,
                patmos_core::Clear {
                    black: extra.black,
                    text: extra.hide_text,
                    background: extra.hide_background,
                },
            )
        } else {
            Some(tr.t("nothing-live"))
        };
        if let Some(caption) = caption {
            paint_caption(ui, rect, metrics, &caption);
        }
        paint_live_tag(
            ui,
            rect,
            metrics,
            &tr.t("live-monitor-tag"),
            background.filter(|_| live),
        );
    }
    if let Some(rect) = pictures.next {
        let next = match shows {
            Shows::Lyric => Shows::Lyric,
            Shows::Deck(_) => Shows::Deck("4"),
            Shows::Nothing | Shows::Video => Shows::Nothing,
        };
        let text = (next == Shows::Lyric).then(|| lyric(2));
        paint_picture(
            ui,
            rect,
            metrics,
            next,
            background,
            text.as_deref(),
            &Extra::default(),
        );
    }
}

/// The stand-in for the output picture.
pub(super) fn paint_picture(
    ui: &egui::Ui,
    rect: Rect,
    metrics: Metrics,
    shows: Shows,
    background: Option<&str>,
    text: Option<&str>,
    extra: &Extra<'_>,
) {
    let painter = ui.painter_at(rect);
    let theme = ui.theme();
    painter.rect_filled(rect, 0.0, Color32::BLACK);
    if extra.black || shows == Shows::Nothing {
        return;
    }
    let mark = |label: &str| {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            patmos_kit::semibold(metrics.px(TextRole::Title.size())),
            theme.text.soft,
        );
    };
    match shows {
        Shows::Deck(number) => {
            painter.rect_filled(rect.shrink(rect.width() * 0.08), 0.0, theme.surface.hover);
            mark(number);
        }
        Shows::Video => {
            painter.rect_filled(rect, 0.0, theme.surface.control);
            mark("▶");
        }
        Shows::Lyric | Shows::Nothing => {
            if background.is_some() && !extra.hide_background {
                painter.rect_filled(rect, 0.0, theme.surface.hover);
            }
            if let Some(text) = text {
                crate::output::paint_slide(&painter, rect, text, &Template::standard(), 1.0);
            }
        }
    }
}

/// A caption in the middle of the picture, as today's monitor caption on this screen.
fn paint_caption(ui: &egui::Ui, rect: Rect, metrics: Metrics, text: &str) {
    let theme = ui.theme();
    let font = patmos_kit::semibold(metrics.px(TextRole::Body.size()));
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, theme.text.primary);
    let pad = metrics.px(patmos_kit::space::SM);
    let back = Rect::from_center_size(rect.center(), galley.size() + egui::vec2(pad * 2.0, pad));
    ui.painter().rect_filled(
        back,
        metrics.radius(patmos_kit::radius::SM),
        theme.surface.scrim,
    );
    ui.painter().galley(
        back.center() - galley.size() / 2.0,
        galley,
        theme.text.primary,
    );
}

const TAG_H: f32 = 16.0;

/// Today's "AO VIVO" pill and the background name. The operator view no longer draws them.
fn paint_live_tag(
    ui: &egui::Ui,
    picture: Rect,
    metrics: Metrics,
    tag: &str,
    background: Option<&str>,
) {
    if picture.width() <= 0.0 || picture.height() <= 0.0 {
        return;
    }
    let inset = metrics.px(patmos_kit::space::XS);
    let pad = metrics.px(patmos_kit::space::SM);
    let height = metrics.px(TAG_H);
    let font = patmos_kit::semibold(metrics.px(TextRole::Key.size()));
    let room = (picture.width() - inset * 2.0 - pad * 2.0).max(0.0);
    let pill = |text: &str, bottom: bool, fill: Color32| {
        let text = patmos_kit::ellipsize(ui, text, font.clone(), room);
        if text.is_empty() {
            return;
        }
        let width = ui
            .painter()
            .layout_no_wrap(text.clone(), font.clone(), Color32::PLACEHOLDER)
            .size()
            .x
            + pad * 2.0;
        let top = if bottom {
            picture.bottom() - inset - height
        } else {
            picture.top() + inset
        };
        let rect = Rect::from_min_size(
            Pos2::new(picture.left() + inset, top),
            Vec2::new(width, height),
        );
        ui.painter()
            .rect_filled(rect, metrics.radius(patmos_kit::radius::SM), fill);
        patmos_kit::paint_text(
            ui,
            rect,
            &text,
            font.clone(),
            ui.theme().tones.accent.text,
            Align2::CENTER_CENTER,
        );
    };
    pill(tag, false, ui.theme().tones.danger.fill);
    if let Some(name) = background {
        pill(name, true, ui.theme().surface.scrim);
    }
}

/// An announcement band at the foot of the picture.
fn paint_announcement(ui: &egui::Ui, rect: Rect, metrics: Metrics, en: bool) {
    let theme = ui.theme();
    let band = Rect::from_min_max(
        egui::pos2(rect.left(), rect.bottom() - rect.height() * 0.16),
        rect.right_bottom(),
    );
    ui.painter().rect_filled(band, 0.0, theme.surface.scrim);
    let text = if en {
        "Youth retreat on 10–12 January"
    } else {
        "Retiro de jovens de 10 a 12 de janeiro"
    };
    ui.painter().text(
        band.center(),
        Align2::CENTER_CENTER,
        text,
        patmos_kit::regular(metrics.px(TextRole::Small.size())),
        theme.text.primary,
    );
}
