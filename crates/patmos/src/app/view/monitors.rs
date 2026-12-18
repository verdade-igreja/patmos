//! Programa: a heading row, a 16:9 picture as wide as the column allows, and the info row
//! under it. Próximo sits under that: a heading and a 16:9 picture of the same width, with no
//! info row. The slot's height is a function of the column width ([`live_slot_height`]), so
//! the picture fills the width at any scale. The split of the column is [`super::shell::regions`].
//! The info row keeps its height in every state, so the picture does not jump.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use patmos_kit::{self, Metrics, TextRole, space};

use super::top_bar::AutoMark;

/// The heading row over the picture, at scale 1.
pub(crate) const HEADING_H: f32 = 22.0;
/// The row under the picture. Always reserved.
pub(crate) const INFO_H: f32 = 22.0;
/// Auto's time bar, at the top of the info row.
pub(crate) const AUTO_BAR_H: f32 = 3.0;
/// The live outline, outside the picture, while something is on the output and the projector is open.
pub(crate) const LIVE_STROKE: f32 = 2.0;
/// The cleared badge in the heading row.
pub(crate) const PILL_H: f32 = 18.0;

/// The amber outline is on only while something is on the output and the projector window is open.
pub(crate) fn program_is_live(on_air: bool, projection_open: bool) -> bool {
    on_air && projection_open
}

/// Captions and the row under Programa. The pictures are painted by the caller.
pub(crate) struct State<'a> {
    pub live_heading: &'a str,
    pub live_badge: Option<&'a str>,
    /// "Congelado · F5". Takes the whole info row while the output is frozen.
    pub frozen: Option<&'a str>,
    /// "Fundo: <name>", while a background is chosen.
    pub background: Option<&'a str>,
    pub auto_mark: AutoMark,
    /// "Auto · 6 s", shown while [`AutoMark::Remaining`].
    pub auto_label: &'a str,
    /// "Auto aguardando · aperte →", shown while [`AutoMark::Waiting`].
    pub waiting: &'a str,
    /// Output width divided by output height. The slot stays 16:9; the picture inside it does not.
    pub output_aspect: f32,
}

/// Height of the live slot for a column `width` wide: padding, the heading, a 16:9 picture
/// the full width inside the padding, the info row, padding.
pub(crate) fn live_slot_height(width: f32, metrics: Metrics) -> f32 {
    let pad = metrics.space(space::MD);
    let gap = metrics.space(space::SM);
    let picture_w = (width - pad * 2.0).max(0.0);
    pad + metrics.px(HEADING_H)
        + gap
        + (picture_w * 9.0 / 16.0).round()
        + gap
        + metrics.px(INFO_H)
        + pad
}

/// Próximo's picture, 16:9 and as wide as Programa's, for a column `width` wide.
fn next_picture_size(width: f32, metrics: Metrics) -> Vec2 {
    let pad = metrics.space(space::MD);
    let w = (width - pad * 2.0).max(0.0);
    Vec2::new(w, (w * 9.0 / 16.0).round())
}

/// Height of Próximo's slot under Programa's: the rest of the `space::LG` gap under the info
/// row, the heading, the picture and padding. No info row.
pub(super) fn next_slot_height(width: f32, metrics: Metrics) -> f32 {
    let pad = metrics.space(space::MD);
    (metrics.space(space::LG) - pad).max(0.0)
        + metrics.px(HEADING_H)
        + metrics.space(space::SM)
        + next_picture_size(width, metrics).y
        + pad
}

/// Próximo: the heading in `text.soft` and the picture, left-aligned. Returns where the
/// caller paints the next slide, fitted to `output_aspect`; `None` when the slot is hidden.
pub(super) fn show_next(
    ui: &mut egui::Ui,
    slot: Rect,
    metrics: Metrics,
    heading: &str,
    output_aspect: f32,
) -> Option<Rect> {
    if slot.width() <= 0.0 || slot.height() <= 0.0 {
        return None;
    }
    let theme = ui.theme();
    ui.painter().rect_filled(slot, 0, theme.surface.bg);
    let pad = metrics.space(space::MD);
    let left = slot.left() + pad;
    let head = Rect::from_min_size(
        Pos2::new(left, slot.top() + (metrics.space(space::LG) - pad).max(0.0)),
        Vec2::new((slot.width() - pad * 2.0).max(0.0), metrics.px(HEADING_H)),
    );
    let font = metrics.strong(TextRole::Body);
    let fitted = patmos_kit::ellipsize(ui, heading, font.clone(), head.width());
    patmos_kit::paint_text(
        ui,
        head,
        &fitted,
        font,
        theme.text.soft,
        Align2::LEFT_CENTER,
    );
    let bounds = Rect::from_min_size(
        Pos2::new(left, head.bottom() + metrics.space(space::SM)),
        next_picture_size(slot.width(), metrics),
    );
    Some(super::viewer::fit_aspect(bounds, output_aspect))
}

/// Heading, the 16:9 picture and the info row. `None` when the slot is hidden.
/// `salt` names this monitor's child `Ui`, so two of them can be drawn in one frame.
pub(super) fn show(
    ui: &mut egui::Ui,
    slot: Rect,
    metrics: Metrics,
    state: &State<'_>,
    salt: &str,
) -> Option<Rect> {
    if slot.width() <= 0.0 || slot.height() <= 0.0 {
        return None;
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(slot)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(slot);
    let _ = child.allocate_rect(slot, egui::Sense::hover());
    child.painter().rect_filled(slot, 0, ui.theme().surface.bg);

    let pad = metrics.space(space::MD);
    let gap = metrics.space(space::SM);
    let inner_w = (slot.width() - pad * 2.0).max(0.0);
    let heading = Rect::from_min_size(
        Pos2::new(slot.left() + pad, slot.top() + pad),
        Vec2::new(inner_w, metrics.px(HEADING_H)),
    );
    paint_heading(
        &child,
        heading,
        metrics,
        state.live_heading,
        state.live_badge,
    );
    let picture_h = (inner_w * 9.0 / 16.0).round();
    let picture_bounds = Rect::from_min_size(
        Pos2::new(slot.left() + pad, heading.bottom() + gap),
        Vec2::new(inner_w, picture_h),
    );
    let info = Rect::from_min_size(
        Pos2::new(slot.left() + pad, picture_bounds.bottom() + gap),
        Vec2::new(inner_w, metrics.px(INFO_H)),
    );
    paint_info_row(&child, info, metrics, state);
    Some(super::viewer::fit_aspect(
        picture_bounds,
        state.output_aspect,
    ))
}

/// "Programa" on the left. The cleared badge, when there is one, keeps the right and the
/// heading ellipsizes into what remains.
fn paint_heading(ui: &egui::Ui, rect: Rect, metrics: Metrics, heading: &str, badge: Option<&str>) {
    let theme = ui.theme();
    let font = metrics.strong(TextRole::Body);
    let gap = metrics.space(space::SM);
    let badge_w = badge.map(|text| pill_width(ui, metrics, text).min(rect.width()));
    let room = match badge_w {
        Some(width) => (rect.width() - width - gap).max(0.0),
        None => rect.width(),
    };
    if room > 0.0 {
        let fitted = patmos_kit::ellipsize(ui, heading, font.clone(), room);
        let head = Rect::from_min_max(
            rect.left_top(),
            Pos2::new(rect.left() + room, rect.bottom()),
        );
        patmos_kit::paint_text(
            ui,
            head,
            &fitted,
            font,
            theme.text.primary,
            Align2::LEFT_CENTER,
        );
    }
    if let (Some(text), Some(width)) = (badge, badge_w) {
        let pill = Rect::from_min_size(
            Pos2::new(
                rect.right() - width,
                rect.center().y - metrics.px(PILL_H) * 0.5,
            ),
            Vec2::new(width, metrics.px(PILL_H)),
        );
        paint_pill(ui, pill, metrics, text);
    }
}

fn pill_width(ui: &egui::Ui, metrics: Metrics, text: &str) -> f32 {
    text_width(ui, text, metrics.strong(TextRole::Small)) + metrics.space(space::SM) * 2.0
}

fn paint_pill(ui: &egui::Ui, rect: Rect, metrics: Metrics, text: &str) {
    let theme = ui.theme();
    ui.painter().rect_filled(
        rect,
        metrics.radius(patmos_kit::radius::SM),
        theme.warm_fill,
    );
    let font = metrics.strong(TextRole::Small);
    let room = (rect.width() - metrics.space(space::SM) * 2.0).max(0.0);
    let fitted = patmos_kit::ellipsize(ui, text, font.clone(), room);
    patmos_kit::paint_text(
        ui,
        rect,
        &fitted,
        font,
        theme.black_text,
        Align2::CENTER_CENTER,
    );
}

/// The background and Auto, or the frozen notice. The rectangle is always reserved.
fn paint_info_row(ui: &egui::Ui, row: Rect, metrics: Metrics, state: &State<'_>) {
    if row.width() <= 0.0 || row.height() <= 0.0 {
        return;
    }
    let theme = ui.theme();
    if let Some(frozen) = state.frozen {
        paint_pill(ui, row, metrics, frozen);
        return;
    }
    // The bar's band stays reserved while Auto is waiting or off, so the labels do not jump.
    let bar_h = metrics.px(AUTO_BAR_H);
    let text = Rect::from_min_max(Pos2::new(row.left(), row.top() + bar_h), row.max);
    if let AutoMark::Remaining(left) = state.auto_mark {
        let track = Rect::from_min_size(row.min, Vec2::new(row.width(), bar_h));
        ui.painter().rect_filled(track, 0, theme.surface.control);
        let fill = Rect::from_min_size(
            row.min,
            Vec2::new(row.width() * left.clamp(0.0, 1.0), bar_h),
        );
        ui.painter().rect_filled(fill, 0, theme.accent.base);
    }
    let (auto, strong) = match state.auto_mark {
        AutoMark::Off => ("", false),
        AutoMark::Remaining(_) => (state.auto_label, false),
        AutoMark::Waiting => (state.waiting, true),
    };
    let auto_w = if auto.is_empty() {
        0.0
    } else {
        text_width(ui, auto, metrics.strong(TextRole::Small)) + metrics.space(space::SM)
    };
    if let Some(background) = state.background {
        let room = (text.width() - auto_w - metrics.space(space::SM)).max(0.0);
        let fitted = patmos_kit::ellipsize(ui, background, metrics.font(TextRole::Small), room);
        patmos_kit::paint_text(
            ui,
            text,
            &fitted,
            metrics.font(TextRole::Small),
            theme.text.soft,
            Align2::LEFT_CENTER,
        );
    }
    if !auto.is_empty() {
        patmos_kit::paint_text(
            ui,
            text,
            auto,
            if strong {
                metrics.strong(TextRole::Small)
            } else {
                metrics.font(TextRole::Small)
            },
            if strong {
                theme.text.primary
            } else {
                theme.text.soft
            },
            Align2::RIGHT_CENTER,
        );
    }
}

/// Largest 16:9 rectangle inside `bounds`, centred. Empty when `bounds` cannot hold one.
pub(super) fn fit_16_9(bounds: Rect) -> Rect {
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
        return Rect::from_min_size(bounds.min, Vec2::ZERO);
    }
    let aspect = 16.0 / 9.0;
    let height_at_full_width = bounds.width() / aspect;
    let size = if height_at_full_width <= bounds.height() {
        Vec2::new(bounds.width(), height_at_full_width)
    } else {
        Vec2::new(bounds.height() * aspect, bounds.height())
    };
    Rect::from_center_size(bounds.center(), size)
}

fn text_width(ui: &egui::Ui, text: &str, font: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, ui.theme().text.primary)
        .size()
        .x
}

#[cfg(test)]
mod tests {
    use super::super::{SizeChoice, window_metrics};
    use super::*;

    fn slot(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    #[test]
    fn the_picture_is_16_9_and_depends_only_on_the_slot() {
        let wide = fit_16_9(slot(304.0, 200.0));
        let aspect = wide.width() / wide.height();
        assert!((aspect - 16.0 / 9.0).abs() < 0.01, "{aspect}");
        assert!(wide.width() <= 304.0 + 0.1);
        assert!(wide.height() <= 200.0 + 0.1);

        let tall = fit_16_9(slot(100.0, 400.0));
        assert!((tall.width() / tall.height() - 16.0 / 9.0).abs() < 0.01);
        assert!((tall.width() - 100.0).abs() < 0.1);

        let again = fit_16_9(slot(304.0, 200.0));
        assert_eq!(wide, again);
        assert_eq!(fit_16_9(slot(0.0, 200.0)).width(), 0.0);
    }

    fn texts_of(live: Rect, state: &State<'_>) -> (Option<Rect>, Vec<(String, Rect)>) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let mut picture = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(2000.0, 1200.0))),
                ..Default::default()
            },
            |ui| {
                let metrics = window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto);
                picture = show(ui, live, metrics, state, "monitor-live");
            },
        );
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect_text(&clipped.shape, &mut texts);
        }
        output.textures_delta.clear();
        (picture, texts)
    }

    fn collect_text(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(text) => {
                let rect = Rect::from_min_size(text.pos, text.galley.size());
                out.push((text.galley.text().to_owned(), rect));
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|inner| collect_text(inner, out)),
            _ => {}
        }
    }

    fn state<'a>(badge: Option<&'a str>, frozen: bool) -> State<'a> {
        State {
            live_heading: "Ao vivo",
            live_badge: badge,
            frozen: frozen.then_some("Congelado · F5"),
            background: None,
            auto_mark: AutoMark::Off,
            auto_label: "",
            waiting: "Auto aguardando · aperte →",
            output_aspect: 16.0 / 9.0,
        }
    }

    #[test]
    fn the_live_picture_fills_the_column_width_at_16_9() {
        let metrics = window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto);
        let pad = metrics.px(patmos_kit::space::MD);
        for width in [304.0_f32, 380.0, 480.0] {
            let height = live_slot_height(width, metrics);
            let live = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height));
            let (picture, _) = texts_of(live, &state(None, false));
            let picture = picture.expect("a picture");
            let aspect = picture.width() / picture.height();
            assert!((aspect - 16.0 / 9.0).abs() < 0.02, "{width}: {aspect}");
            assert!(
                (picture.width() - (width - pad * 2.0)).abs() < 0.5,
                "{width}: {picture:?}"
            );
        }
    }

    #[test]
    fn the_badge_and_the_frozen_notice_are_drawn() {
        let metrics = window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto);
        let live = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(380.0, live_slot_height(380.0, metrics)),
        );
        let (_, texts) = texts_of(live, &state(Some("Preto · Sem letra"), true));
        for wanted in ["Preto · Sem letra", "Congelado"] {
            assert!(
                texts.iter().any(|(text, _)| text.contains(wanted)),
                "{wanted} in {texts:?}"
            );
        }
        let (_, quiet) = texts_of(live, &state(None, false));
        assert!(!quiet.iter().any(|(text, _)| text.contains("Congelado")));
        assert!(!quiet.iter().any(|(text, _)| text.contains("AO VIVO")));
    }

    #[test]
    fn the_outline_is_live_only_while_on_air_and_the_projector_is_open() {
        assert!(program_is_live(true, true));
        assert!(!program_is_live(true, false));
        assert!(!program_is_live(false, true));
        assert!(!program_is_live(false, false));
    }

    #[test]
    fn the_badge_wins_and_the_caption_fits_at_both_windows() {
        use patmos_core::Clear;

        use crate::i18n::Tr;

        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            for lang in ["pt-BR", "en"] {
                let tr = Tr::new(lang);
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                let badge = super::super::super::right_column::clear_badge(
                    &tr,
                    Clear {
                        black: true,
                        text: true,
                        background: true,
                    },
                )
                .expect("three flags");
                let heading = tr.t("monitor-program");
                let width = column_width(w, h);
                let live = Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(width, live_slot_height(width, metrics)),
                );
                let mut shown = state(Some(&badge), false);
                shown.live_heading = &heading;
                let (picture, texts) = draw_at(w, h, live, &shown);
                let picture = picture.expect("picture");
                let head = fitted(&texts, &heading).expect("heading");
                let mark = fitted(&texts, &badge).expect("badge");
                assert!(
                    head.right() <= mark.left() + 0.5,
                    "{lang} {w}×{h}: {head:?} overlaps {mark:?}"
                );
                assert!(mark.right() <= live.right() + 0.5, "{mark:?} past {live:?}");
                let caption = tr.t("projection-off");
                let plate = caption_plate_of(w, h, picture, &caption).expect("caption");
                assert!(
                    plate.width() <= picture.width() + 0.5
                        && plate.height() <= picture.height() + 0.5,
                    "{lang} {w}×{h}: caption {plate:?} outside {picture:?}"
                );
                assert!(picture.contains(plate.center()));
            }
        }
    }

    /// The right column's width at a window, the same formula as the shell.
    fn column_width(window_w: f32, window_h: f32) -> f32 {
        use super::super::shell::{self, OpenItem};
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(window_w, window_h));
        let metrics = window_metrics(window.size(), SizeChoice::Auto);
        shell::regions(
            window,
            shell::Visibility {
                panel: true,
                live_monitor: true,
                strip: true,
                graph: false,
                fundos: true,
                preview: false,
            },
            metrics,
            shell::Centre {
                open: OpenItem::Song,
                busy: shell::Busy::None,
                page: false,
            },
        )
        .live_monitor
        .width()
    }

    struct Painted {
        picture: Option<Rect>,
        texts: Vec<(String, Rect)>,
        rects: Vec<(Rect, egui::Color32)>,
    }

    fn draw_at(
        w: f32,
        h: f32,
        live: Rect,
        state: &State<'_>,
    ) -> (Option<Rect>, Vec<(String, Rect)>) {
        let painted = drawn(w, h, live, state);
        (painted.picture, painted.texts)
    }

    fn drawn(w: f32, h: f32, live: Rect, state: &State<'_>) -> Painted {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let mut picture = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
                ..Default::default()
            },
            |ui| {
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                picture = show(ui, live, metrics, state, "monitor-live");
            },
        );
        let mut texts = Vec::new();
        let mut rects = Vec::new();
        for clipped in &output.shapes {
            collect_text(&clipped.shape, &mut texts);
            collect_rects(&clipped.shape, &mut rects);
        }
        output.textures_delta.clear();
        Painted {
            picture,
            texts,
            rects,
        }
    }

    fn collect_rects(shape: &egui::Shape, out: &mut Vec<(Rect, egui::Color32)>) {
        match shape {
            egui::Shape::Rect(rect) => out.push((rect.rect, rect.fill)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|inner| collect_rects(inner, out)),
            _ => {}
        }
    }

    fn fitted(texts: &[(String, Rect)], full: &str) -> Option<Rect> {
        texts
            .iter()
            .find(|(text, _)| {
                text == full
                    || (text.ends_with('…') && full.starts_with(text.trim_end_matches('…')))
            })
            .map(|(_, rect)| *rect)
    }

    fn caption_plate_of(w: f32, h: f32, picture: Rect, caption: &str) -> Option<Rect> {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let mut plate = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
                ..Default::default()
            },
            |ui| {
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                plate = super::super::super::right_column::paint_program_status(
                    ui,
                    picture,
                    metrics,
                    Some(caption),
                    false,
                );
            },
        );
        output.textures_delta.clear();
        plate
    }

    #[test]
    fn frozen_wins_over_auto_and_the_background() {
        let metrics = window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto);
        let width = column_width(1280.0, 680.0);
        let live = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(width, live_slot_height(width, metrics)),
        );
        let mut shown = state(None, true);
        shown.background = Some("Fundo: Montanhas");
        shown.auto_mark = AutoMark::Remaining(0.4);
        shown.auto_label = "Auto · 6 s";
        let Painted {
            picture,
            texts,
            rects,
        } = drawn(1280.0, 680.0, live, &shown);
        let picture = picture.expect("picture");
        assert!(texts.iter().any(|(text, _)| text == "Congelado · F5"));
        assert!(!texts.iter().any(|(text, _)| text.contains("Fundo:")));
        assert!(!texts.iter().any(|(text, _)| text.contains("Auto")));
        let theme = patmos_kit::Theme::patmos();
        assert!(
            !rects
                .iter()
                .any(|(rect, fill)| rect.top() >= picture.bottom() && *fill == theme.accent.base)
        );
    }

    #[test]
    fn auto_label_and_bar_follow_the_mark() {
        let metrics = window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto);
        let width = column_width(1280.0, 680.0);
        let live = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(width, live_slot_height(width, metrics)),
        );
        let pad = metrics.space(space::MD);
        let gap = metrics.space(space::SM);
        let inner = width - pad * 2.0;
        let theme = patmos_kit::Theme::patmos();

        let mut running = state(None, false);
        running.auto_mark = AutoMark::Remaining(0.4);
        running.auto_label = "Auto · 6 s";
        let Painted {
            picture,
            texts,
            rects,
        } = drawn(1280.0, 680.0, live, &running);
        let picture = picture.expect("picture");
        assert!(texts.iter().any(|(text, _)| text == "Auto · 6 s"));
        let bar = rects
            .iter()
            .find(|(_, fill)| *fill == theme.accent.base)
            .map(|(rect, _)| *rect)
            .expect("fill");
        let track = rects
            .iter()
            .find(|(_, fill)| *fill == theme.surface.control)
            .map(|(rect, _)| *rect)
            .expect("track");
        let bar_h = metrics.px(AUTO_BAR_H);
        assert!((bar.height() - bar_h).abs() < 0.1, "{bar:?}");
        assert!((track.height() - bar_h).abs() < 0.1, "{track:?}");
        assert!((track.width() - inner).abs() < 0.5, "{track:?}");
        assert!((bar.width() - inner * 0.4).abs() < 0.5, "{bar:?}");
        assert!((bar.top() - (picture.bottom() + gap)).abs() < 0.5);

        let mut waiting = state(None, false);
        waiting.auto_mark = AutoMark::Waiting;
        let Painted { texts, rects, .. } = drawn(1280.0, 680.0, live, &waiting);
        assert!(
            texts
                .iter()
                .any(|(text, _)| text == "Auto aguardando · aperte →")
        );
        assert!(!rects.iter().any(|(_, fill)| *fill == theme.accent.base));
        assert!(!rects.iter().any(|(_, fill)| *fill == theme.surface.control));

        let Painted { texts, rects, .. } = drawn(1280.0, 680.0, live, &state(None, false));
        assert!(!texts.iter().any(|(text, _)| text.contains("Auto")));
        assert!(!rects.iter().any(|(_, fill)| *fill == theme.accent.base));
    }

    #[test]
    fn the_info_row_has_the_same_height_in_every_state() {
        let metrics = window_metrics(Vec2::new(1280.0, 680.0), SizeChoice::Auto);
        let width = column_width(1280.0, 680.0);
        let live = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(width, live_slot_height(width, metrics)),
        );
        let mut running = state(None, false);
        running.background = Some("Fundo: Montanhas");
        running.auto_mark = AutoMark::Remaining(0.4);
        running.auto_label = "Auto · 6 s";
        let mut waiting = state(None, false);
        waiting.background = Some("Fundo: Montanhas");
        waiting.auto_mark = AutoMark::Waiting;
        let mut frozen = state(None, true);
        frozen.background = Some("Fundo: Montanhas");
        frozen.auto_mark = AutoMark::Remaining(0.4);
        frozen.auto_label = "Auto · 6 s";
        let quiet = drawn(1280.0, 680.0, live, &state(None, false)).picture;
        for shown in [&running, &waiting, &frozen] {
            let Painted { picture, rects, .. } = drawn(1280.0, 680.0, live, shown);
            assert_eq!(picture, quiet, "the picture moved");
            if shown.frozen.is_some() {
                let pill = rects
                    .iter()
                    .find(|(_, fill)| *fill == patmos_kit::Theme::patmos().warm_fill)
                    .map(|(rect, _)| *rect)
                    .expect("frozen row");
                assert!((pill.height() - metrics.px(INFO_H)).abs() < 0.1, "{pill:?}");
            }
        }
    }

    #[test]
    fn a_long_background_ellipsizes_before_auto_and_waiting_fits_at_680() {
        use crate::i18n::Tr;

        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            for lang in ["pt-BR", "en"] {
                let tr = Tr::new(lang);
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                let width = column_width(w, h);
                let live = Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(width, live_slot_height(width, metrics)),
                );
                let long_name = "Montanhas ao amanhecer sobre o vale comprido";
                let long = tr.t_args("monitor-background", &[("name", long_name.to_owned())]);
                let auto = tr.t_args(
                    "monitor-auto-running",
                    &[(
                        "time",
                        tr.t_args("slide-duration", &[("seconds", "6".into())]),
                    )],
                );
                let mut running = state(None, false);
                running.background = Some(&long);
                running.auto_mark = AutoMark::Remaining(0.4);
                running.auto_label = &auto;
                let Painted { texts, .. } = drawn(w, h, live, &running);
                let background = texts
                    .iter()
                    .find(|(text, _)| text.ends_with('…') || text == &long)
                    .expect("background line");
                let auto_text = texts
                    .iter()
                    .find(|(text, _)| text == &auto)
                    .expect("auto label stays whole");
                assert!(
                    background.0.ends_with('…'),
                    "{lang} {w}×{h}: {background:?} did not give way"
                );
                assert!(
                    background.1.right() <= auto_text.1.left() + 0.5,
                    "{lang} {w}×{h}: {:?} overlaps {:?}",
                    background.1,
                    auto_text.1
                );

                let short_name = if lang == "en" {
                    "Mountains"
                } else {
                    "Montanhas"
                };
                let short = tr.t_args("monitor-background", &[("name", short_name.to_owned())]);
                let waiting_label = tr.t("monitor-auto-waiting");
                let mut waiting = state(None, false);
                waiting.background = Some(&short);
                waiting.auto_mark = AutoMark::Waiting;
                waiting.waiting = &waiting_label;
                let Painted { texts, .. } = drawn(w, h, live, &waiting);
                let wait = texts
                    .iter()
                    .find(|(text, _)| text == &waiting_label)
                    .unwrap_or_else(|| panic!("{lang} {w}×{h}: waiting missing in {texts:?}"));
                let fundo = texts
                    .iter()
                    .find(|(text, _)| text.starts_with("Fundo:") || text.starts_with("Background:"))
                    .expect("background");
                assert!(
                    fundo.1.right() <= wait.1.left() + 0.5,
                    "{lang} {w}×{h}: {:?} overlaps {:?}",
                    fundo.1,
                    wait.1
                );
                if (w, h) == (1280.0, 680.0) {
                    assert_eq!(fundo.0, short, "{lang}: the short name should fit at 680");
                }
            }
        }
    }

    #[test]
    fn next_is_the_same_width_as_program_left_aligned_and_has_no_info_row() {
        for (w, h) in [(1280.0, 680.0), (1920.0, 1080.0), (960.0, 510.0)] {
            let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
            let width = column_width(w, h);
            let live = Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(width, live_slot_height(width, metrics)),
            );
            let next = Rect::from_min_size(
                live.left_bottom(),
                Vec2::new(width, next_slot_height(width, metrics)),
            );
            let (program, _) =
                drawn_with(w, h, |ui| show(ui, live, metrics, &state(None, false), "l"));
            let (picture, texts) = drawn_with(w, h, |ui| {
                show_next(ui, next, metrics, "Próximo", 16.0 / 9.0)
            });
            let (program, picture) = (program.expect("program"), picture.expect("next"));
            assert!(
                (picture.width() - program.width()).abs() < 1.0,
                "{w}×{h}: {picture:?} against {program:?}"
            );
            assert!((picture.width() / picture.height() - 16.0 / 9.0).abs() < 0.02);
            assert_eq!(picture.left(), program.left());
            assert!(picture.bottom() <= next.bottom() + 0.5);
            let pad = metrics.space(space::MD);
            assert!(
                (next.bottom() - picture.bottom() - pad).abs() < 0.5,
                "no info row"
            );
            let head = fitted(&texts, "Próximo").expect("heading");
            assert!(head.top() >= next.top() && head.bottom() <= picture.top());
        }
    }

    #[test]
    fn a_long_end_caption_ellipsizes_inside_the_next_picture() {
        use crate::i18n::Tr;
        let title = "Manhã no monte das oliveiras onde o sol nasce sobre todos nós para sempre";
        for (w, h) in [(1280.0, 680.0), (960.0, 510.0)] {
            for lang in ["pt-BR", "en"] {
                let tr = Tr::new(lang);
                let metrics = window_metrics(Vec2::new(w, h), SizeChoice::Auto);
                let width = column_width(w, h);
                let next = Rect::from_min_size(
                    Pos2::new(0.0, live_slot_height(width, metrics)),
                    Vec2::new(width, next_slot_height(width, metrics)),
                );
                let (picture, _) = drawn_with(w, h, |ui| {
                    show_next(ui, next, metrics, "Próximo", 16.0 / 9.0)
                });
                let picture = picture.expect("next");
                let caption = tr.t_args("monitor-next-end", &[("title", title.to_owned())]);
                let plate = caption_plate_of(w, h, picture, &caption).expect("caption");
                assert!(
                    plate.left() >= picture.left() - 0.5 && plate.right() <= picture.right() + 0.5,
                    "{lang} {w}×{h}: {plate:?} outside {picture:?}"
                );
            }
        }
    }

    fn drawn_with(
        w: f32,
        h: f32,
        draw: impl FnOnce(&mut egui::Ui) -> Option<Rect>,
    ) -> (Option<Rect>, Vec<(String, Rect)>) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let mut picture = None;
        let mut draw = Some(draw);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
                ..Default::default()
            },
            |ui| {
                if let Some(draw) = draw.take() {
                    picture = draw(ui);
                }
            },
        );
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect_text(&clipped.shape, &mut texts);
        }
        output.textures_delta.clear();
        (picture, texts)
    }
}
