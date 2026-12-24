//! Part 04, Monitors and the Fundos strip: the new right column and strip, drawn by the draft
//! view (`view/monitors_design.rs`) over today's window (the `centre-today` fixture).
//!
//! It follows the session's answers (`docs/design/04-monitors/session.md`): the strip stays under
//! the centre, Programa keeps only its outline, Próximo is smaller, and a tile goes on air by the
//! centre's rule.

use eframe::egui::{self, Rect};
use patmos_kit::ThemeExt;

use super::super::view::centre_design::Entry;
use super::super::view::monitors_design::{Auto, Column, Picture, Strip, Tile, column, strip};
use super::super::view::{
    AutoMark, Busy, Centre, OpenItem, SizeChoice, Visibility, column_and_strip_rects,
    window_metrics,
};
use super::Screen;
use super::centre_today::{self, Extra, FRAMES};
use super::monitors_today::{Shows, paint_picture};
use crate::i18n::Tr;

pub(super) const SCREEN: Screen = Screen {
    name: "monitors",
    states: &[
        "idle",
        "song",
        "song-end",
        "black",
        "frozen",
        "no-projection",
        "auto",
        "auto-waiting",
        "video",
        "tile-selected",
        "tile-menu",
    ],
    frames: FRAMES,
    draw,
};

pub(super) const IMAGES: [(&str, &str); 6] = [
    ("Céu de manhã", "Morning sky"),
    ("Montanhas", "Mountains"),
    ("Trigo dourado", "Golden wheat"),
    ("Mar calmo", "Calm sea"),
    ("Luzes da cidade", "City lights"),
    ("Cruz ao entardecer", "Cross at dusk"),
];
pub(super) const VIDEOS: [(&str, &str); 4] = [
    ("Partículas", "Particles"),
    ("Nuvens lentas", "Slow clouds"),
    ("Ondas de luz", "Light waves"),
    ("Bokeh azul", "Blue bokeh"),
];
/// The tile whose background is on the output (0-based). Its library key is this plus one.
pub(super) const CHOSEN: usize = 1;
/// The tile selected with the switch off.
pub(super) const SELECTED: usize = 3;

/// One state of the monitors fixture, shared with `monitors-built`.
pub(super) struct Scene {
    pub centre: &'static str,
    pub open: OpenItem,
    pub shows: Shows,
    /// The centre's switch is off: a click selects a tile.
    pub preview: bool,
    pub black: bool,
    pub frozen: bool,
    pub projection: bool,
    pub videos: bool,
    pub auto: AutoMark,
    /// The live song is on its last slide.
    pub end: bool,
}

pub(super) fn scene(state: &str) -> Scene {
    let (centre, open, shows) = match state {
        "idle" => ("nothing", OpenItem::Nothing, Shows::Nothing),
        "auto" | "auto-waiting" => ("deck", OpenItem::Deck, Shows::Deck("3")),
        "video" => ("video", OpenItem::Video, Shows::Video),
        _ => ("song-quick", OpenItem::Song, Shows::Lyric),
    };
    Scene {
        centre,
        open,
        shows,
        preview: state == "tile-selected",
        black: state == "black",
        frozen: state == "frozen",
        projection: state != "no-projection",
        videos: state == "video",
        auto: match state {
            "auto" => AutoMark::Remaining(0.4),
            "auto-waiting" => AutoMark::Waiting,
            _ => AutoMark::Off,
        },
        end: state == "song-end",
    }
}

pub(super) fn names(videos: bool, en: bool) -> Vec<&'static str> {
    let list: &[(&str, &str)] = if videos { &VIDEOS } else { &IMAGES };
    list.iter()
        .map(|(pt, en_name)| if en { *en_name } else { *pt })
        .collect()
}

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let en = lang == "en";
    let l = |pt: &'static str, e: &'static str| if en { e } else { pt };
    let tr = Tr::new(lang);
    let scene = scene(state);
    let extra = Extra {
        black: scene.black,
        frozen: scene.frozen,
        auto: scene.auto,
        projection: scene.projection,
        ..Extra::default()
    };
    let _ = centre_today::draw_with(ui, scene.centre, lang, scene.preview, &extra);

    let window = ui.ctx().content_rect();
    let metrics = window_metrics(window.size(), SizeChoice::Auto);
    let visibility = Visibility {
        panel: true,
        live_monitor: true,
        strip: true,
        graph: false,
        fundos: true,
        fundos_rows: 1,
        preview: scene.preview,
    };
    let centre = Centre {
        open: scene.open,
        busy: Busy::None,
        page: false,
        fundos_expanded: false,
    };
    let (right, fundos) = column_and_strip_rects(window, visibility, centre);

    let videos = scene.videos;
    let names = names(videos, en);
    let shows = scene.shows;
    let on_air = shows != Shows::Nothing;
    let background = on_air.then(|| names[CHOSEN]);
    let fundo = background.map(|name| format!("{} {name}", l("Fundo:", "Background:")));
    let program = tr.t("monitor-program");
    let next = tr.t("monitor-next");
    let nothing = tr.t("nothing-live");
    let black_label = tr.t("badge-black");
    let off = tr.t("projection-off");
    let song_title = centre_today::title(en);
    let end = format!("{} {song_title}", l("Fim de", "End of"));
    let col = Column {
        program: &program,
        next: &next,
        live: on_air && scene.projection,
        badge: scene.black.then_some(black_label.as_str()),
        caption: if !scene.projection {
            Some(off.as_str())
        } else if !on_air {
            Some(nothing.as_str())
        } else if scene.black {
            Some(black_label.as_str())
        } else {
            None
        },
        dim: !scene.projection,
        background: fundo.as_deref(),
        auto: match state {
            "auto" => Auto::Running(0.4, l("Auto · 6 s", "Auto · 6 s")),
            "auto-waiting" => {
                Auto::Waiting(l("Auto aguardando · aperte →", "Auto waiting · press →"))
            }
            _ => Auto::Off,
        },
        frozen: scene.frozen.then(|| l("Congelado · F5", "Frozen · F5")),
        next_caption: match shows {
            Shows::Nothing => Some(nothing.as_str()),
            Shows::Video => Some(l("Nada depois", "Nothing after")),
            _ if scene.end => Some(end.as_str()),
            _ => None,
        },
    };
    let song = centre_today::song(en);
    let cards = centre_today::cards(&tr, &song, None);
    let lyric = |at: usize| {
        cards
            .get(at)
            .map_or(String::new(), |card| card.text.clone())
    };
    let live_text = lyric(1);
    let next_text = lyric(2);
    let at_end = scene.end;
    column(ui, right, metrics, &col, &|ui, rect, which| {
        let (what, text) = match (which, shows) {
            (Picture::Next, _) if at_end => (Shows::Nothing, None),
            (Picture::Program, Shows::Lyric) => (Shows::Lyric, Some(live_text.as_str())),
            (Picture::Program, other) => (other, None),
            (Picture::Next, Shows::Lyric) => (Shows::Lyric, Some(next_text.as_str())),
            (Picture::Next, Shows::Deck(_)) => (Shows::Deck("4"), None),
            (Picture::Next, _) => (Shows::Nothing, None),
        };
        let extra = Extra {
            black: which == Picture::Program && scene.black,
            ..Extra::default()
        };
        paint_picture(ui, rect, metrics, what, background, text, &extra);
    });

    let tiles: Vec<Tile<'_>> = names
        .iter()
        .enumerate()
        .map(|(index, name)| Tile {
            name,
            video: videos,
            on_air: on_air && index == CHOSEN,
            hidden: scene.black,
            selected: scene.preview && index == SELECTED,
        })
        .collect();
    let menu = [
        Entry::Item(l("Usar como fundo", "Use as background"), None, false),
        Entry::Item(l("Tirar fundo", "Remove background"), Some("F4"), false),
        Entry::Separator,
        Entry::Item(
            l("Encaixe do arquivo", "File's fit"),
            Some(l("Preencher", "Fill")),
            true,
        ),
        Entry::Item(l("Visualizar", "Preview"), None, false),
    ];
    let strip_in = Strip {
        heading: l("Fundos", "Backgrounds"),
        playlist: l("Culto", "Service"),
        images: l("Imagens", "Images"),
        videos: l("Vídeos", "Videos"),
        on_videos: videos,
        tiles: &tiles,
        hidden: l(" · escondido", " · hidden"),
        menu: (state == "tile-menu").then_some((CHOSEN, &menu[..])),
    };
    let theme = ui.theme();
    strip(
        ui,
        fundos,
        metrics,
        &strip_in,
        &|painter, rect: Rect, index| {
            let fill = if videos || index % 2 == 0 {
                theme.surface.hover
            } else {
                theme.surface.control
            };
            painter.rect_filled(rect, 0, fill);
        },
    );
}
