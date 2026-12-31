//! The player that opens over the window from "Pré-visualizar" on a background video.
//!
//! It shows the video looping and silent under a sample text, so the operator sees how a
//! slide would read on it. It never touches the output. The red "Fechar" closes it.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use crate::i18n::Tr;
use patmos_kit::{self, Metrics};

const BG_SAMPLE_TEXT: f32 = 0.09;

/// What the player shows.
pub(crate) struct State<'a> {
    /// The video's name.
    pub title: &'a str,
    /// The latest frame, once the file has opened.
    pub frame: Option<&'a egui::TextureHandle>,
    /// "Que bom estar aqui" or the like, drawn over the picture.
    pub sample: &'a str,
    /// A fundo animado look, playing. `None` for a file.
    pub look: Option<super::fundo::Picture>,
    /// Width over height of the picture: the projector's.
    pub aspect: f32,
    /// How a file meets the screen, its pixels and the output's. `None` fills the picture.
    pub placed: Option<(patmos_core::Encaixe, [u32; 2], [u32; 2])>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Close,
}

/// The player rectangle in `window`: a 16:9 picture under a title row, centred, with a margin.
#[cfg(test)]
pub(crate) fn player_rect(window: Rect, metrics: Metrics) -> Rect {
    player_rect_aspect(window, metrics, 16.0 / 9.0)
}

/// The player at `aspect` (width over height), as large as the window allows.
pub(crate) fn player_rect_aspect(window: Rect, metrics: Metrics, aspect: f32) -> Rect {
    let aspect = if aspect > 0.0 { aspect } else { 16.0 / 9.0 };
    let margin = metrics.px(patmos_kit::space::XXL);
    let pad = metrics.px(patmos_kit::space::MD);
    let title_h = metrics.px(patmos_kit::TITLE_H);
    let max_w = (window.width() - margin * 2.0).max(0.0);
    let max_h = (window.height() - margin * 2.0).max(0.0);
    let chrome_h = title_h + pad * 2.0;
    let mut picture_w = (max_w - pad * 2.0).max(0.0);
    let mut picture_h = picture_w / aspect;
    let room_h = (max_h - chrome_h).max(0.0);
    if picture_h > room_h {
        picture_h = room_h;
        picture_w = picture_h * aspect;
    }
    let width = picture_w + pad * 2.0;
    let height = picture_h + chrome_h;
    Rect::from_center_size(window.center(), Vec2::new(width.max(0.0), height.max(0.0)))
}

/// The picture inside [`player_rect`].
#[cfg(test)]
pub(crate) fn picture_rect(player: Rect, metrics: Metrics) -> Rect {
    picture_rect_aspect(player, metrics, 16.0 / 9.0)
}

fn picture_rect_aspect(player: Rect, metrics: Metrics, aspect: f32) -> Rect {
    let pad = metrics.px(patmos_kit::space::MD);
    let top = player.top() + metrics.px(patmos_kit::TITLE_H) + pad;
    super::viewer::fit_aspect(
        Rect::from_min_max(
            Pos2::new(player.left() + pad, top),
            Pos2::new(player.right() - pad, player.bottom() - pad),
        ),
        aspect,
    )
}

pub(super) fn show(
    ctx: &egui::Context,
    window: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let backdrop = egui::Area::new(egui::Id::unique("bg-preview-backdrop"))
        .order(egui::Order::Tooltip)
        .fixed_pos(window.min)
        .constrain(false)
        .show(ctx, |ui| {
            let (rect, ground) =
                ui.allocate_exact_size(window.size(), egui::Sense::click_and_drag());
            patmos_kit::not_a_control(&ground);
            ui.painter()
                .rect_filled(rect, 0.0, ui.theme().surface.backdrop);
        });
    let _ = backdrop;
    let player = player_rect_aspect(window, metrics, state.aspect);
    if player.width() <= 0.0 || player.height() <= 0.0 {
        return intents;
    }
    let closed = egui::Area::new(egui::Id::unique("bg-preview-player"))
        .order(egui::Order::Tooltip)
        .fixed_pos(player.min)
        .constrain(false)
        .show(ctx, |ui| paint_player(ui, player, metrics, tr, state))
        .inner;
    if closed {
        intents.push(Intent::Close);
    }
    intents
}

fn paint_player(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    state: &State<'_>,
) -> bool {
    patmos_kit::not_a_control(&ui.allocate_rect(rect, egui::Sense::click_and_drag()));
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(metrics.radius(patmos_kit::radius::LG)),
        ui.theme().surface.card,
        egui::Stroke::new(1.0, ui.theme().border.subtle),
        egui::StrokeKind::Inside,
    );
    let pad = metrics.px(patmos_kit::space::MD);
    let title_row = Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width(), metrics.px(patmos_kit::TITLE_H)),
    );
    let button = Rect::from_min_size(
        Pos2::new(
            rect.right() - pad - metrics.px(super::purpose::CLOSE_W),
            title_row.center().y - metrics.px(patmos_kit::Size::Sm.height()) * 0.5,
        ),
        Vec2::new(
            metrics.px(super::purpose::CLOSE_W),
            metrics.px(patmos_kit::Size::Sm.height()),
        ),
    );
    patmos_kit::paint_text(
        ui,
        Rect::from_min_max(
            Pos2::new(rect.left() + pad, title_row.top()),
            Pos2::new(
                (button.left() - pad).max(rect.left() + pad),
                title_row.bottom(),
            ),
        ),
        state.title,
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Title.size())),
        ui.theme().text.primary,
        Align2::LEFT_CENTER,
    );
    let picture = picture_rect_aspect(rect, metrics, state.aspect);
    ui.painter().rect_filled(picture, 0, egui::Color32::BLACK);
    if let Some(look) = &state.look {
        super::fundo::paint_picture(ui, picture, metrics, look);
    } else {
        match state.frame {
            Some(texture) => {
                let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                let (to, uv) = state
                    .placed
                    .and_then(|(mode, pixels, frame)| {
                        // A file with no stored size is measured by what was decoded.
                        let pixels = if pixels.contains(&0) {
                            texture.resolution().map(|side| side as u32)
                        } else {
                            pixels
                        };
                        super::viewer::fitted(picture, pixels, frame, mode)
                    })
                    .unwrap_or((picture, whole));
                ui.painter_at(picture)
                    .image(texture.id(), to, uv, egui::Color32::WHITE);
            }
            None => patmos_kit::paint_text(
                ui,
                picture,
                &tr.t("bg-preview-opening"),
                patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                ui.theme().text.muted,
                Align2::CENTER_CENTER,
            ),
        }
    }
    let size = picture.height() * BG_SAMPLE_TEXT;
    let font = patmos_kit::semibold(size);
    let shadow = Vec2::splat((size * 0.06).max(1.0));
    let text_area = picture.shrink(pad);
    paint_sample(
        ui,
        text_area.translate(shadow),
        state.sample,
        font.clone(),
        ui.theme().surface.scrim_strong,
    );
    paint_sample(ui, text_area, state.sample, font, egui::Color32::WHITE);
    let mut close_ui = patmos_kit::place(ui, button, "bg-preview-close");
    let label = tr.t("floating-close");
    let pressed =
        super::purpose::close_button(&mut close_ui, metrics, "bg-preview-close-button", &label);
    pressed.intent.is_some()
}

/// Paints `text` centred in `rect`, wrapped onto as many lines as the width needs (never cut
/// with an ellipsis, which hid the end of the sample sentence).
fn paint_sample(ui: &egui::Ui, rect: Rect, text: &str, font: egui::FontId, color: egui::Color32) {
    let galley = sample_galley(ui.ctx(), rect.width(), text, font, color);
    // With a centred layout job the galley's x origin is the middle of its rows.
    let pos = egui::pos2(rect.center().x, rect.center().y - galley.size().y * 0.5);
    ui.painter().with_clip_rect(rect).galley(pos, galley, color);
}

fn sample_galley(
    ctx: &egui::Context,
    width: f32,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
) -> std::sync::Arc<egui::Galley> {
    ctx.fonts_mut(|fonts| {
        let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width);
        job.halign = egui::Align::Center;
        fonts.layout_job(job)
    })
}

#[cfg(test)]
mod tests {
    use super::super::{SizeChoice, window_metrics};
    use super::*;

    #[test]
    fn a_sample_wider_than_the_picture_wraps_instead_of_being_cut() {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let font = patmos_kit::semibold(40.0);
        let mut rows = 0;
        let mut text = String::new();
        ctx.run_ui(egui::RawInput::default(), |_ui| {
            let galley = sample_galley(
                &ctx,
                300.0,
                "Grande é o Senhor e muito digno de louvor",
                font.clone(),
                egui::Color32::WHITE,
            );
            rows = galley.rows.len();
            text = galley.text().to_owned();
        })
        .drop_without_applying_deltas();
        assert!(rows >= 2, "{rows} rows");
        assert!(text.ends_with("louvor"), "{text}");
    }

    fn window(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    #[test]
    fn the_player_is_16_9_and_fits_the_window() {
        for (w, h) in [(1280.0, 680.0), (1920.0, 1010.0), (900.0, 500.0)] {
            let win = window(w, h);
            let metrics = window_metrics(win.size(), SizeChoice::Auto);
            let player = player_rect(win, metrics);
            assert!(win.contains_rect(player), "{w}x{h}: {player:?}");
            let picture = picture_rect(player, metrics);
            assert!(player.contains_rect(picture));
            assert!(
                (picture.width() / picture.height() - 16.0 / 9.0).abs() < 0.01,
                "{w}x{h}"
            );
        }
    }

    #[test]
    fn the_picture_fills_the_sheet_at_the_design_window() {
        for lang in ["pt-BR", "en"] {
            let win = window(1280.0, 680.0);
            let metrics = window_metrics(win.size(), SizeChoice::Auto);
            let player = player_rect(win, metrics);
            let picture = picture_rect(player, metrics);
            assert!(win.contains_rect(player), "{lang}: {player:?}");
            assert!(
                picture.width() > 760.0,
                "{lang}: the picture stays at the old 760 cap: {}",
                picture.width()
            );
            let look = player_rect_aspect(win, metrics, 16.0 / 9.0);
            assert!(win.contains_rect(look), "{lang} look: {look:?}");
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            let tr = Tr::new(lang);
            let title = if lang == "en" {
                "Light rays"
            } else {
                "Raios de luz"
            };
            let sample = tr.t("bg-preview-sample");
            let state = State {
                title,
                frame: None,
                sample: &sample,
                look: Some(super::super::fundo::Picture::Stand {
                    field: ui_stand_field(),
                    light: ui_stand_light(),
                }),
                aspect: 16.0 / 9.0,
                placed: None,
            };
            let input = egui::RawInput {
                screen_rect: Some(win),
                ..Default::default()
            };
            ctx.run_ui(input.clone(), |_ui| {
                let _ = show(&ctx, win, metrics, &tr, &state);
            })
            .drop_without_applying_deltas();
            ctx.run_ui(input, |_ui| {
                let _ = show(&ctx, win, metrics, &tr, &state);
            })
            .drop_without_applying_deltas();
            assert!(
                patmos_kit::scroll_overflow(&ctx) <= 0.0,
                "{lang}: the look preview sheet overflowed"
            );
        }
    }

    fn ui_stand_field() -> egui::Color32 {
        patmos_kit::color_from_rgba([5, 8, 26, 255])
    }

    fn ui_stand_light() -> egui::Color32 {
        patmos_kit::color_from_rgba([212, 140, 100, 255])
    }

    #[test]
    fn the_red_button_closes_and_a_click_elsewhere_does_not() {
        let win = window(1280.0, 680.0);
        let metrics = window_metrics(win.size(), SizeChoice::Auto);
        let tr = Tr::new("pt-BR");
        let state = State {
            title: "Nuvens",
            frame: None,
            sample: "Grande é o Senhor",
            look: None,
            aspect: 16.0 / 9.0,
            placed: None,
        };
        let run = |ctx: &egui::Context, events: Vec<egui::Event>| {
            let mut out = Vec::new();
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(win),
                    events,
                    ..Default::default()
                },
                |_ui| {
                    out = show(ctx, win, metrics, &tr, &state);
                },
            )
            .drop_without_applying_deltas();
            out
        };
        let press = |pos: Pos2, down: bool| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: down,
            modifiers: egui::Modifiers::NONE,
        };
        let click = |pos: Pos2| {
            let ctx = egui::Context::default();
            crate::operator::apply_style(&ctx);
            run(&ctx, Vec::new());
            run(&ctx, Vec::new());
            run(&ctx, vec![egui::Event::PointerMoved(pos), press(pos, true)]);
            run(&ctx, vec![press(pos, false)])
        };
        let player = player_rect(win, metrics);
        let close = Pos2::new(
            player.right()
                - metrics.px(patmos_kit::space::MD)
                - metrics.px(super::super::purpose::CLOSE_W) * 0.5,
            player.top() + metrics.px(patmos_kit::TITLE_H) * 0.5,
        );
        assert_eq!(click(close), vec![Intent::Close]);
        assert!(click(player.center()).is_empty());
        assert!(click(Pos2::new(4.0, 4.0)).is_empty());
    }
}
