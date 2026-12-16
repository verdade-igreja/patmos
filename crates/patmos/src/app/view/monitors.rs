//! "Ao vivo": caption, a 16:9 picture as wide as the column allows, and the strip under it.
//! The slot's height is a function of the column width ([`live_slot_height`]), so the
//! picture fills the width at any scale. The split of the column is [`super::shell::regions`].
//! Auto's time bar, or "aguardando você", sits under "Ao vivo" and keeps its height while
//! Auto is off, so the picture does not jump.

use eframe::egui::{self, Align2, Pos2, Rect, Vec2};
use patmos_kit::ThemeExt;

use patmos_kit::{self, Metrics};

use super::top_bar::AutoMark;

const MON_TAG_H: f32 = 16.0;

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

const CAPTION_H: f32 = 22.0;
const STRIP_H: f32 = 18.0;

/// The corner tags over the live picture. They are painted after the picture, by the caller.
#[derive(Clone, Copy)]
pub(crate) struct Overlay<'a> {
    /// "AO VIVO".
    pub tag: &'a str,
    /// The name of the background that is on, small, in the bottom corner.
    pub background: Option<&'a str>,
}

/// "AO VIVO" at the top left of the live picture and the background's name at the bottom left.
pub(crate) fn overlay(ui: &egui::Ui, picture: Rect, metrics: Metrics, over: Overlay<'_>) {
    if picture.width() <= 0.0 || picture.height() <= 0.0 {
        return;
    }
    let inset = metrics.px(patmos_kit::space::XS);
    let pad = metrics.px(patmos_kit::space::SM);
    let height = metrics.px(MON_TAG_H);
    let font = patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Key.size()));
    let room = (picture.width() - inset * 2.0 - pad * 2.0).max(0.0);
    let pill = |text: &str, bottom: bool, fill: egui::Color32| {
        let text = patmos_kit::ellipsize(ui, text, font.clone(), room);
        if text.is_empty() {
            return;
        }
        let width = text_width(ui, &text, font.clone()) + pad * 2.0;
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
    pill(over.tag, false, ui.theme().tones.danger.fill);
    if let Some(name) = over.background {
        pill(name, true, ui.theme().surface.scrim);
    }
}

/// Height of the live slot for a column `width` wide: padding, caption, a 16:9 picture the
/// full width inside the padding, the auto strip, padding.
pub(super) fn live_slot_height(width: f32, metrics: Metrics) -> f32 {
    let pad = metrics.px(patmos_kit::space::MD);
    let picture_w = (width - pad * 2.0).max(0.0);
    pad + metrics.px(CAPTION_H)
        + metrics.px(patmos_kit::space::SM)
        + (picture_w * 9.0 / 16.0).round()
        + metrics.px(STRIP_H)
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

/// Caption, the 16:9 picture and the auto strip. `None` when the slot is hidden.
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

    let pad = metrics.px(patmos_kit::space::MD);
    let caption_h = metrics.px(CAPTION_H);
    let strip_h = metrics.px(STRIP_H);
    let caption = Rect::from_min_size(
        Pos2::new(slot.left() + pad, slot.top() + pad),
        Vec2::new((slot.width() - pad * 2.0).max(0.0), caption_h),
    );
    paint_caption(
        &child,
        caption,
        metrics,
        state.live_heading,
        state.live_badge,
    );
    let strip = Rect::from_min_size(
        Pos2::new(slot.left() + pad, slot.bottom() - pad - strip_h),
        Vec2::new((slot.width() - pad * 2.0).max(0.0), strip_h),
    );
    match state.frozen {
        Some(notice) => paint_frozen_notice(&child, strip, metrics, notice),
        None => paint_auto_strip(&child, strip, state.auto_mark, state.waiting),
    }
    let picture_bounds = Rect::from_min_max(
        Pos2::new(
            slot.left() + pad,
            caption.bottom() + metrics.px(patmos_kit::space::SM),
        ),
        Pos2::new(slot.right() - pad, strip.top().min(slot.bottom() - pad)),
    );
    Some(super::viewer::fit_aspect(
        picture_bounds,
        state.output_aspect,
    ))
}

fn paint_caption(ui: &egui::Ui, rect: Rect, metrics: Metrics, heading: &str, badge: Option<&str>) {
    let font = patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Body.size()));
    let badge_font = patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size()));
    let heading_w = text_width(ui, heading, font.clone());
    let badge_w = badge
        .map(|text| text_width(ui, text, badge_font.clone()) + metrics.px(patmos_kit::space::SM));
    let fits = badge_w
        .map(|width| heading_w + width <= rect.width())
        .unwrap_or(true);
    if fits {
        if let Some(badge) = badge {
            let badge_rect = Rect::from_min_max(
                Pos2::new(rect.right() - (badge_w.unwrap_or(0.0)), rect.top()),
                rect.right_bottom(),
            );
            patmos_kit::paint_text(
                ui,
                badge_rect,
                badge,
                badge_font,
                ui.theme().emphasis,
                Align2::RIGHT_CENTER,
            );
        }
        let head = Rect::from_min_max(
            rect.left_top(),
            Pos2::new(rect.left() + heading_w, rect.bottom()),
        );
        patmos_kit::paint_text(
            ui,
            head,
            heading,
            font,
            ui.theme().text.primary,
            Align2::LEFT_CENTER,
        );
    } else {
        patmos_kit::paint_text(
            ui,
            rect,
            heading,
            font,
            ui.theme().text.primary,
            Align2::LEFT_CENTER,
        );
    }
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

    fn texts_of(
        live: Rect,
        state: &State<'_>,
        over: Option<Overlay<'_>>,
    ) -> (Option<Rect>, Vec<String>) {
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
                if let (Some(picture), Some(over)) = (picture, over) {
                    overlay(ui, picture, metrics, over);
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

    fn collect_text(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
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
            let (picture, _) = texts_of(live, &state(None, false), None);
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
    fn the_badge_the_frozen_notice_and_the_tags_are_drawn() {
        let live = Rect::from_min_size(Pos2::ZERO, Vec2::new(380.0, 260.0));
        let over = Overlay {
            tag: "AO VIVO",
            background: Some("Nuvens"),
        };
        let (_, texts) = texts_of(live, &state(Some("Preto · Sem letra"), true), Some(over));
        for wanted in ["Preto · Sem letra", "Congelado", "AO VIVO", "Nuvens"] {
            assert!(
                texts.iter().any(|text| text.contains(wanted)),
                "{wanted} in {texts:?}"
            );
        }
        let (_, quiet) = texts_of(live, &state(None, false), None);
        assert!(!quiet.iter().any(|text| text.contains("Congelado")));
        assert!(!quiet.iter().any(|text| text.contains("AO VIVO")));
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
        let (live_picture, _) = texts_of(area, &live, None);
        let (next_picture, _) = texts_of(area, &next, None);
        assert!(live_picture.is_some());
        assert_eq!(live_picture, next_picture);
    }
}
