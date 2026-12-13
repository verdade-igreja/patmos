//! Design only (part 01, Shell): two candidate layouts of the operator window.
//!
//! Both reuse today's run order, slide column, centre preview, live monitor and backgrounds,
//! and draw what is new: the top bar, the collapsed event header and the right column.
//! A: the commands stay in the top bar; the right column is Programa, Prévia and the fundos.
//! B: a slim top bar; the right column is Programa, the command block and Prévia; the fundos
//! are a strip docked under the centre.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use patmos_kit::{
    self, Button, Icon, IconButton, Metrics, ShortcutButton, Size, TextRole, ThemeExt, Variant,
    Width,
};

use super::centre::{self, Split};
use super::shell::FrameIn;
use super::{backgrounds, monitors, run_order, top_bar, window_metrics};
use crate::i18n::Tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShellVariant {
    A,
    B,
    /// The mix: A's top bar with the keys, B's fundos strip under the centre,
    /// and only Programa and Próximo in the right column.
    C,
}

const TOP_H: f32 = 48.0;
const SLIM_TOP_H: f32 = 40.0;
const PANEL_MIN: f32 = 252.0;
const PANEL_MAX: f32 = 320.0;
const RIGHT_MIN: f32 = 304.0;
const RIGHT_MAX: f32 = 480.0;
/// C's right column holds only Programa and Próximo.
const RIGHT_MAX_C: f32 = 384.0;
/// Below this, A drops Prévia so the fundos keep a usable grid.
const FUNDOS_MIN: f32 = 300.0;
/// B's docked fundos strip: header row and one row of tiles.
const STRIP_H: f32 = 176.0;
const SHORTCUT_W: f32 = 112.0;
/// Below this window width (design points) A folds the menus into one button.
const MENUS_FOLD_W: f32 = 1600.0;
/// Below this centre width (design points) B's fundos header uses its compact widths.
const FUNDOS_WIDE: f32 = 1000.0;
/// The "Patmos" word at the left of the top bar.
const BRAND_W: f32 = 88.0;
/// The widest the fundos fit control gets.
const FIT_MAX: f32 = 360.0;

struct Words {
    menus: [&'static str; 7],
    menu: &'static str,
    live: &'static str,
    program: &'static str,
    preview: &'static str,
    fundos: &'static str,
    images: &'static str,
    videos: &'static str,
    fit: [&'static str; 4],
    black: &'static str,
    keys: [(&'static str, &'static str); 6],
    event: &'static str,
}

fn words(english: bool) -> Words {
    if english {
        Words {
            menus: [
                "Run order",
                "Songs",
                "Slides",
                "Media",
                "Announcements",
                "Settings",
                "View",
            ],
            menu: "Menu",
            live: "LIVE",
            program: "Program",
            preview: "Next",
            fundos: "Backgrounds",
            images: "Images",
            videos: "Videos",
            fit: ["Fill", "Fit", "Stretch", "Original"],
            black: "Black",
            keys: [
                ("F1", "Restart"),
                ("F2", "Hide text"),
                ("F4", "Clear bg"),
                ("F5", "Freeze"),
                ("F6", "Clear notices"),
                ("A", "Auto"),
            ],
            event: "Event",
        }
    } else {
        Words {
            menus: [
                "Roteiro",
                "Músicas",
                "Slides",
                "Mídia",
                "Anúncios",
                "Configurações",
                "Ver",
            ],
            menu: "Menu",
            live: "AO VIVO",
            program: "Programa",
            preview: "Próximo",
            fundos: "Fundos",
            images: "Imagens",
            videos: "Vídeos",
            fit: ["Preencher", "Ajustar", "Esticar", "Original"],
            black: "Preto",
            keys: [
                ("F1", "Reiniciar"),
                ("F2", "Esconder texto"),
                ("F4", "Tirar fundo"),
                ("F5", "Congelar"),
                ("F6", "Tirar anúncios"),
                ("A", "Auto"),
            ],
            event: "Evento",
        }
    }
}

pub(crate) fn shell_design(ui: &mut egui::Ui, variant: ShellVariant, tr: &Tr, input: &FrameIn<'_>) {
    let window = ui.max_rect();
    let _ = ui.allocate_rect(window, Sense::hover());
    let metrics = window_metrics(window.size());
    let theme = ui.theme();
    let words = words(tr.lang() == "en");
    ui.painter().rect_filled(window, 0, theme.surface.bg);

    let design_w = window.width() / metrics.scale;
    let panel_w = metrics.px((PANEL_MIN + (design_w - 1280.0) / 8.0).clamp(PANEL_MIN, PANEL_MAX));
    // C holds only the two monitors, so its column grows slower and gives the centre the room.
    let (right_rate, right_max) = match variant {
        ShellVariant::C => (8.0, RIGHT_MAX_C),
        _ => (4.0, RIGHT_MAX),
    };
    let right_w =
        metrics.px((RIGHT_MIN + (design_w - 1280.0) / right_rate).clamp(RIGHT_MIN, right_max));
    let top_h = metrics.px(match variant {
        ShellVariant::A | ShellVariant::C => TOP_H,
        ShellVariant::B => SLIM_TOP_H,
    });
    let top = Rect::from_min_size(window.min, Vec2::new(window.width(), top_h));
    let body = Rect::from_min_max(Pos2::new(window.left(), top.bottom()), window.max);
    let left = Rect::from_min_size(body.min, Vec2::new(panel_w, body.height()));
    let right = Rect::from_min_max(Pos2::new(body.right() - right_w, body.top()), body.max);
    let mut centre = Rect::from_min_max(
        Pos2::new(left.right(), body.top()),
        Pos2::new(right.left(), body.bottom()),
    );

    let _ = run_order::show(ui, left, metrics, true, tr, &input.run_order);
    event_header(ui, left, metrics, input.run_order.heading, words.event);

    let strip = match variant {
        ShellVariant::A => None,
        ShellVariant::B | ShellVariant::C => {
            let strip = Rect::from_min_max(
                Pos2::new(centre.left(), centre.bottom() - metrics.px(STRIP_H)),
                centre.max,
            );
            centre.max.y = strip.top();
            Some(strip)
        }
    };
    let slides_w = (centre.width() * 0.3).round();
    let zero = Rect::from_min_size(centre.min, Vec2::ZERO);
    let click_mode = top_bar::click_mode_text(tr, false);
    let _ = centre::show_split(
        ui,
        Split {
            hint: if input.song.is_some() { zero } else { centre },
            slides: Rect::from_min_size(centre.min, Vec2::new(slides_w, centre.height())),
            graph: zero,
            preview: Rect::from_min_max(
                Pos2::new(centre.left() + slides_w, centre.top()),
                centre.max,
            ),
        },
        metrics,
        true,
        tr,
        &click_mode,
        input.song.as_ref(),
    );
    if let Some(strip) = strip {
        fundos_strip(ui, strip, metrics, &words, input);
    }

    let (live_text, next_text) = slide_texts(input);
    let program_h = monitors::live_slot_height(right.width(), metrics);
    let program = Rect::from_min_size(right.min, Vec2::new(right.width(), program_h));
    monitor(ui, program, metrics, input, words.program, live_text, true);
    match variant {
        ShellVariant::A => {
            let mut rest = Rect::from_min_max(Pos2::new(right.left(), program.bottom()), right.max);
            if rest.height() - program_h >= metrics.px(FUNDOS_MIN) {
                let next = Rect::from_min_size(rest.min, Vec2::new(right.width(), program_h));
                monitor(ui, next, metrics, input, words.preview, next_text, false);
                rest.min.y = next.bottom();
            }
            let _ = backgrounds::show(ui, rest, metrics, tr, &input.backgrounds);
        }
        ShellVariant::C => {
            let next = Rect::from_min_size(
                Pos2::new(right.left(), program.bottom()),
                Vec2::new(right.width(), program_h),
            );
            if next.bottom() <= right.bottom() {
                monitor(ui, next, metrics, input, words.preview, next_text, false);
            }
        }
        ShellVariant::B => {
            let block = Rect::from_min_max(Pos2::new(right.left(), program.bottom()), right.max);
            let used = command_block(ui, block, metrics, &words);
            let rest = Rect::from_min_max(Pos2::new(right.left(), used), right.max);
            if rest.height() >= program_h {
                let next = Rect::from_min_size(rest.min, Vec2::new(right.width(), program_h));
                monitor(ui, next, metrics, input, words.preview, next_text, false);
            }
        }
    }
    let divider = Stroke::new(1.0, theme.border.subtle);
    ui.painter().vline(right.left(), right.y_range(), divider);

    top_bar_design(ui, top, metrics, variant, &words, input);
}

fn slide_texts(input: &FrameIn<'_>) -> (Option<String>, Option<String>) {
    let Some(song) = &input.song else {
        return (None, None);
    };
    let at = song.chosen;
    let text = |index: usize| song.cards.get(index).map(|card| card.text.clone());
    (at.and_then(text), at.and_then(|at| text(at + 1)))
}

fn child(ui: &mut egui::Ui, rect: Rect, salt: &str) -> egui::Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing = Vec2::ZERO;
    child
}

/// The event name and a "⋯" menu, over the run order's own toolbar.
fn event_header(ui: &mut egui::Ui, column: Rect, metrics: Metrics, name: &str, tip: &str) {
    let theme = ui.theme();
    let rect = run_order::parts(column, metrics).toolbar;
    ui.painter().rect_filled(rect, 0, theme.surface.bg);
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let pad = metrics.space(patmos_kit::space::LG);
    let button = metrics.px(patmos_kit::size::CONTROL);
    let text = Rect::from_min_max(
        Pos2::new(rect.left() + pad, rect.top()),
        Pos2::new(rect.right() - pad - button - pad, rect.bottom()),
    );
    patmos_kit::paint_text(
        ui,
        text,
        name,
        metrics.strong(TextRole::Title),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    let at = Rect::from_min_size(
        Pos2::new(rect.right() - pad - button, rect.center().y - button / 2.0),
        Vec2::splat(button),
    );
    let mut row = child(ui, at, "event-menu");
    let _ = IconButton::new(Icon::Dots, tip)
        .variant(Variant::Ghost)
        .show(&mut row, metrics, "event-dots");
}

fn top_bar_design(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    variant: ShellVariant,
    words: &Words,
    input: &FrameIn<'_>,
) {
    let theme = ui.theme();
    ui.painter().rect_filled(rect, 0, theme.surface.panel);
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let pad = metrics.space(patmos_kit::space::LG);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    let mut row = child(ui, inner, "design-top");
    patmos_kit::paint_text(
        &row,
        Rect::from_min_size(inner.min, Vec2::new(metrics.px(BRAND_W), inner.height())),
        "Patmos",
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    row.add_space(metrics.px(BRAND_W));
    // With the keys in the bar, a window under 1600 wide folds the menus into one.
    let fold = variant != ShellVariant::B && rect.width() / metrics.scale < MENUS_FOLD_W;
    if fold {
        let _ = Button::new(words.menu)
            .variant(Variant::Ghost)
            .size(Size::Sm)
            .width(Width::Fit)
            .icon(Icon::List)
            .show(&mut row, metrics, "design-menu");
    } else {
        for (index, menu) in words.menus.iter().enumerate() {
            let _ = Button::new(menu)
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .width(Width::Fit)
                .show(&mut row, metrics, ("design-menu", index));
        }
    }
    row.add_space(metrics.space(patmos_kit::space::XXL));

    let commands_w = match variant {
        ShellVariant::A | ShellVariant::C => {
            let gap = metrics.space(patmos_kit::space::XS);
            metrics.px(SHORTCUT_W) * 7.0 + gap * 6.0
        }
        ShellVariant::B => 0.0,
    };
    let status = Rect::from_min_max(
        Pos2::new(row.cursor().left(), inner.top()),
        Pos2::new(inner.right() - commands_w - pad, inner.bottom()),
    );
    on_air(ui, status, metrics, words, input);
    if variant != ShellVariant::B {
        let strip = Rect::from_min_max(
            Pos2::new(inner.right() - commands_w, inner.top()),
            inner.max,
        );
        let mut keys = child(ui, strip, "design-keys");
        let gap = metrics.space(patmos_kit::space::XS);
        let mut all: Vec<(&str, &str)> = words.keys.to_vec();
        all.insert(2, ("F3", words.black));
        let count = all.len();
        for (index, (key, label)) in all.into_iter().enumerate() {
            let _ = patmos_kit::shortcut_button(
                &mut keys,
                metrics,
                ("design-key", index),
                ShortcutButton {
                    key,
                    label,
                    on: false,
                    enabled: true,
                    warm: false,
                    width: SHORTCUT_W,
                    strong: index + 1 == count,
                },
            );
            keys.add_space(gap);
        }
    }
}

/// Amber "on air" pill, the open item and where it is.
fn on_air(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, words: &Words, input: &FrameIn<'_>) {
    let theme = ui.theme();
    let Some(song) = &input.song else {
        return;
    };
    let font = metrics.strong(TextRole::Small);
    let galley = ui
        .painter()
        .layout_no_wrap(words.live.to_owned(), font.clone(), theme.surface.bg);
    let pill_pad = metrics.space(patmos_kit::space::SM);
    let pill = Rect::from_min_size(
        Pos2::new(
            rect.left(),
            rect.center().y - (galley.size().y + pill_pad) / 2.0,
        ),
        Vec2::new(galley.size().x + pill_pad * 2.0, galley.size().y + pill_pad),
    );
    ui.painter()
        .rect_filled(pill, metrics.radius(patmos_kit::radius::SM), theme.emphasis);
    ui.painter().galley(
        pill.center() - galley.size() / 2.0,
        galley,
        theme.surface.bg,
    );
    let gap = metrics.space(patmos_kit::space::MD);
    let where_at = song
        .chosen
        .map(|at| format!("  {} / {}", at + 1, song.cards.len()))
        .unwrap_or_default();
    let title = Rect::from_min_max(Pos2::new(pill.right() + gap, rect.top()), rect.max);
    patmos_kit::paint_text(
        ui,
        title,
        &format!("{}{where_at}", song.title),
        metrics.strong(TextRole::Body),
        theme.emphasis,
        Align2::LEFT_CENTER,
    );
}

/// A monitor slot with the slide painted in, since the design has no output texture.
fn monitor(
    ui: &mut egui::Ui,
    slot: Rect,
    metrics: Metrics,
    input: &FrameIn<'_>,
    heading: &str,
    text: Option<String>,
    live: bool,
) {
    let theme = ui.theme();
    let state = monitors::State {
        live_heading: heading,
        ..input.monitors
    };
    let Some(picture) = monitors::show(ui, slot, metrics, &state) else {
        return;
    };
    ui.painter().rect_filled(picture, 0, Color32::BLACK);
    if live {
        ui.painter().rect_stroke(
            picture.expand(1.0),
            0,
            Stroke::new(2.0, theme.emphasis),
            StrokeKind::Outside,
        );
    } else {
        ui.painter().rect_stroke(
            picture,
            0,
            Stroke::new(1.0, theme.border.control),
            StrokeKind::Outside,
        );
    }
    if let Some(text) = text {
        let size = picture.height() / 9.0;
        ui.painter().text(
            picture.center(),
            Align2::CENTER_CENTER,
            text,
            patmos_kit::semibold(size),
            Color32::WHITE,
        );
    }
}

/// B's command block: Preto large, then the other keys two to a row.
fn command_block(ui: &mut egui::Ui, rect: Rect, metrics: Metrics, words: &Words) -> f32 {
    let theme = ui.theme();
    let pad = metrics.space(patmos_kit::space::MD);
    let gap = metrics.space(patmos_kit::space::SM);
    let inner = rect.shrink(pad);
    let big_h = metrics.px(Size::Lg.height());
    let row_h = metrics.px(Size::Md.height());
    let rows = words.keys.len().div_ceil(2) as f32;
    let height = big_h + gap + rows * row_h + (rows - 1.0) * gap;
    let block = Rect::from_min_size(inner.min, Vec2::new(inner.width(), height));
    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let mut col = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("design-commands")
            .max_rect(block)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    col.spacing_mut().item_spacing = Vec2::ZERO;
    let unit = metrics.scale;
    let _ = Button::new(words.black)
        .size(Size::Lg)
        .width(Width::Fixed(block.width() / unit))
        .key("F3")
        .show(&mut col, metrics, "design-black");
    col.add_space(gap);
    let half = (block.width() - gap) / 2.0 / unit;
    for (index, pair) in words.keys.chunks(2).enumerate() {
        let mut row = col.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_size(
                    col.cursor().min,
                    Vec2::new(block.width(), row_h),
                ))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        row.spacing_mut().item_spacing = Vec2::ZERO;
        for (slot, (key, label)) in pair.iter().enumerate() {
            let _ = Button::new(label).width(Width::Fixed(half)).key(key).show(
                &mut row,
                metrics,
                ("design-cmd", index * 2 + slot),
            );
            row.add_space(gap);
        }
        col.add_space(row_h + gap);
    }
    block.bottom() + pad
}

/// B's fundos: a header row with the controls, then one row of tiles.
fn fundos_strip(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    words: &Words,
    input: &FrameIn<'_>,
) {
    let theme = ui.theme();
    ui.painter().rect_filled(rect, 0, theme.surface.panel);
    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme.border.subtle),
    );
    let pad = metrics.space(patmos_kit::space::MD);
    let gap = metrics.space(patmos_kit::space::SM);
    let inner = rect.shrink(pad);
    let head = Rect::from_min_size(
        inner.min,
        Vec2::new(inner.width(), metrics.px(patmos_kit::size::CONTROL)),
    );
    let mut row = child(ui, head, "design-fundos-head");
    let wide = rect.width() / metrics.scale >= FUNDOS_WIDE;
    let (label_w, playlist_w, kind_w) = if wide {
        (120.0, 160.0, 200.0)
    } else {
        (72.0, 112.0, 152.0)
    };
    let _ = IconButton::new(Icon::CaretDown, words.fundos)
        .variant(Variant::Ghost)
        .size(Size::Sm)
        .show(&mut row, metrics, "fundos-fold");
    row.add_space(gap);
    patmos_kit::paint_text(
        &row,
        Rect::from_min_size(
            row.cursor().min,
            Vec2::new(metrics.px(label_w), head.height()),
        ),
        words.fundos,
        metrics.strong(TextRole::Body),
        theme.text.primary,
        Align2::LEFT_CENTER,
    );
    row.add_space(metrics.px(label_w));
    let playlist = input
        .backgrounds
        .playlists
        .first()
        .map(String::as_str)
        .unwrap_or_default();
    let _ = Button::new(playlist)
        .size(Size::Sm)
        .width(Width::Fixed(playlist_w))
        .icon(Icon::CaretDown)
        .show(&mut row, metrics, "fundos-playlist");
    row.add_space(gap);
    let _ = patmos_kit::segmented(
        &mut row,
        metrics,
        "fundos-kind",
        patmos_kit::Segmented {
            labels: &[words.images, words.videos],
            selected: 0,
            enabled: true,
            width: kind_w,
        },
    );
    let used = (row.cursor().left() - head.left()) / metrics.scale;
    let fit_w = (head.width() / metrics.scale - used - patmos_kit::space::XL).min(FIT_MAX);
    let right = Rect::from_min_max(
        Pos2::new(head.right() - metrics.px(fit_w), head.top()),
        head.max,
    );
    let mut fit = child(ui, right, "design-fundos-fit");
    let _ = patmos_kit::segmented(
        &mut fit,
        metrics,
        "fundos-fit",
        patmos_kit::Segmented {
            labels: &words.fit,
            selected: 1,
            enabled: true,
            width: fit_w,
        },
    );

    let tiles = Rect::from_min_max(Pos2::new(inner.left(), head.bottom() + gap), inner.max);
    let caption = metrics.px(patmos_kit::size::CAPTION_H);
    let tile_h = tiles.height() - caption;
    let tile_w = tile_h * 16.0 / 9.0;
    let shades = [
        (theme.accent.bg, theme.surface.bg),
        (theme.warm_fill, theme.surface.bg),
        (theme.surface.control, theme.surface.card),
    ];
    let mut x = tiles.left();
    let mut index = 0;
    while x + tile_w <= tiles.right() {
        let picture = Rect::from_min_size(Pos2::new(x, tiles.top()), Vec2::new(tile_w, tile_h));
        let (top, bottom) = shades[index % shades.len()];
        gradient(ui, picture, top, bottom);
        let chosen = input.backgrounds.chosen.is_some() && index == 0;
        if chosen {
            ui.painter().rect_stroke(
                picture,
                metrics.radius(patmos_kit::radius::SM),
                Stroke::new(2.0, theme.emphasis),
                StrokeKind::Outside,
            );
        }
        let name = input
            .backgrounds
            .tiles
            .get(index)
            .map(|tile| tile.name)
            .unwrap_or("");
        patmos_kit::paint_text(
            ui,
            Rect::from_min_size(picture.left_bottom(), Vec2::new(tile_w, caption)),
            name,
            metrics.font(TextRole::Small),
            if chosen {
                theme.emphasis
            } else {
                theme.text.soft
            },
            Align2::LEFT_CENTER,
        );
        x += tile_w + gap;
        index += 1;
    }
}

fn gradient(ui: &egui::Ui, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    ui.painter().add(mesh);
}
