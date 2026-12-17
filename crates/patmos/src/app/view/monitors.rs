//! Programa: a heading row, a 16:9 picture as wide as the column allows, and the info row
//! under it. The slot's height is a function of the column width ([`live_slot_height`]), so
//! the picture fills the width at any scale. The split of the column is [`super::shell::regions`].
//! The info row keeps its height while Auto is off, so the picture does not jump. Ticket 02
//! fills that row; until then it still holds today's auto strip and frozen notice.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use patmos_kit::{self, Metrics, TextRole, space};

use super::top_bar::AutoMark;

/// The heading row over the picture, at scale 1.
pub(crate) const HEADING_H: f32 = 22.0;
/// The row under the picture. Always reserved.
pub(crate) const INFO_H: f32 = 22.0;
/// The live outline, outside the picture, while something is on the output and the projector is open.
pub(crate) const LIVE_STROKE: f32 = 2.0;
/// The cleared badge in the heading row.
pub(crate) const PILL_H: f32 = 18.0;

/// The amber outline is on only while something is on the output and the projector window is open.
pub(crate) fn program_is_live(on_air: bool, projection_open: bool) -> bool {
    on_air && projection_open
}

/// The yellow notice under the live picture while the output is frozen.
#[derive(Clone, Copy)]
pub(crate) struct FrozenNotice<'a> {
    /// "Congelado".
    pub title: &'a str,
    /// "aperte F5 ou clique em Descongelar". Left out when it does not fit.
    pub hint: &'a str,
}

/// Captions and the mark under "Ao vivo". The pictures are painted by the caller.
pub(crate) struct State<'a> {
    pub live_heading: &'a str,
    pub live_badge: Option<&'a str>,
    /// Takes the place of the auto strip while the output is frozen.
    pub frozen: Option<FrozenNotice<'a>>,
    pub auto_mark: AutoMark,
    pub waiting: &'a str,
    /// Output width divided by output height. The slot stays 16:9; the picture inside it does not.
    pub output_aspect: f32,
}

/// Height of the live slot for a column `width` wide: padding, the heading, a 16:9 picture
/// the full width inside the padding, the info row, padding.
pub(super) fn live_slot_height(width: f32, metrics: Metrics) -> f32 {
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

/// The state Próximo is drawn with: its heading, and no badge, frozen notice or
/// auto mark. The strip's height stays reserved, so both slots lay out the same.
pub(super) fn next_state<'a>(live: &State<'a>, heading: &'a str) -> State<'a> {
    State {
        live_heading: heading,
        live_badge: None,
        frozen: None,
        auto_mark: AutoMark::Off,
        waiting: "",
        output_aspect: live.output_aspect,
    }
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
    match state.frozen {
        Some(notice) => paint_frozen_notice(&child, info, metrics, notice),
        None => paint_auto_strip(&child, info, state.auto_mark, state.waiting),
    }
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

/// A yellow bar: "Congelado: hint", or "Congelado" alone when the hint would not fit.
fn paint_frozen_notice(ui: &egui::Ui, rect: Rect, metrics: Metrics, notice: FrozenNotice<'_>) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    ui.painter()
        .rect_filled(rect, patmos_kit::radius::SM, ui.theme().tones.emphasis.fill);
    let font = patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size()));
    let full = format!("{} \u{2014} {}", notice.title, notice.hint);
    let room = rect.width() - metrics.px(patmos_kit::space::SM) * 2.0;
    let text = if text_width(ui, &full, font.clone()) <= room {
        full.as_str()
    } else {
        notice.title
    };
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        font,
        ui.theme().tones.emphasis.text,
        Align2::CENTER_CENTER,
    );
}

fn paint_auto_strip(ui: &egui::Ui, rect: Rect, mark: AutoMark, waiting: &str) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    match mark {
        AutoMark::Remaining(fraction) => {
            let bar = Rect::from_min_size(
                Pos2::new(rect.left(), rect.center().y - 2.0),
                Vec2::new(rect.width(), 4.0),
            );
            ui.painter().rect_filled(bar, 2, ui.theme().surface.control);
            let fill = Rect::from_min_size(
                bar.min,
                Vec2::new(bar.width() * fraction.clamp(0.0, 1.0), bar.height()),
            );
            ui.painter().rect_filled(fill, 2, ui.theme().accent.base);
        }
        AutoMark::Waiting => {
            patmos_kit::paint_text(
                ui,
                rect,
                waiting,
                patmos_kit::regular(12.0),
                ui.theme().text.muted,
                Align2::LEFT_CENTER,
            );
        }
        AutoMark::Off => {}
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
    use super::super::window_metrics;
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
                let metrics = window_metrics(Vec2::new(1280.0, 680.0));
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
            frozen: frozen.then_some(FrozenNotice {
                title: "Congelado",
                hint: "aperte F5",
            }),
            auto_mark: AutoMark::Off,
            waiting: "aguardando você",
            output_aspect: 16.0 / 9.0,
        }
    }

    #[test]
    fn the_live_picture_fills_the_column_width_at_16_9() {
        let metrics = window_metrics(Vec2::new(1280.0, 680.0));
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
        let metrics = window_metrics(Vec2::new(1280.0, 680.0));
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
                let metrics = window_metrics(Vec2::new(w, h));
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
        let metrics = window_metrics(window.size());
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

    fn draw_at(
        w: f32,
        h: f32,
        live: Rect,
        state: &State<'_>,
    ) -> (Option<Rect>, Vec<(String, Rect)>) {
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let mut picture = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
                ..Default::default()
            },
            |ui| {
                let metrics = window_metrics(Vec2::new(w, h));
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
                let metrics = window_metrics(Vec2::new(w, h));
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
    fn next_state_drops_the_badge_the_frozen_notice_and_the_auto_mark() {
        let mut live = state(Some("Preto · Sem letra"), true);
        live.auto_mark = AutoMark::Remaining(0.4);
        live.output_aspect = 4.0 / 3.0;
        let next = next_state(&live, "Próximo");
        assert_eq!(next.live_heading, "Próximo");
        assert!(next.live_badge.is_none());
        assert!(next.frozen.is_none());
        assert_eq!(next.auto_mark, AutoMark::Off);
        assert_eq!(next.waiting, "");
        assert_eq!(next.output_aspect, live.output_aspect);
    }

    #[test]
    fn show_returns_the_same_picture_rect_for_live_and_next() {
        let area = slot(380.0, 260.0);
        let mut live = state(Some("Preto · Sem letra"), true);
        live.auto_mark = AutoMark::Remaining(0.4);
        let next = next_state(&live, "Próximo");
        let (live_picture, _) = texts_of(area, &live);
        let (next_picture, _) = texts_of(area, &next);
        assert!(live_picture.is_some());
        assert_eq!(live_picture, next_picture);
    }
}
