//! Draft for ticket 86: how the images of a deck fill the screen.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use patmos_kit::{Icon, TextRole, Variant, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, DESIGN, HEAD_H, Pen, Row, bottom_bar, middle, say, window};
use super::service::{FOLDED_H, fundos};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-fit",
    states: &["header", "selected", "one-image", "run-order"],
    frames: DESIGN,
    draw,
};

const COUNT: usize = 8;
const PICKED: [usize; 3] = [3, 4, 6];
const MENU_W: f32 = 232.0;
const ROW_H: f32 = 35.0;
/// Fotos in the run order.
const DECK_ROW: f32 = 3.0;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, false);
    let mut pen = Pen { ui, m };
    let theme = pen.theme();
    let mut centre = parts.centre;
    centre.max.y -= m.px(FOLDED_H);
    let below = Rect::from_min_max(
        centre.left_bottom(),
        Pos2::new(parts.window.right(), parts.bottom.top()),
    );
    fundos(&mut pen, below, false, lang);
    bottom_bar(&mut pen, &parts, lang, Bar::at(parts.left.right()));
    pen.fill(centre, theme.surface.bg);
    let under = Rect::from_min_max(
        parts.right.min + Vec2::new(0.0, parts.right.width() * 9.0 / 16.0 + m.px(HEAD_H)),
        Pos2::new(parts.right.right(), centre.bottom()),
    );
    pen.fill(under, theme.surface.bg);

    let picked: &[usize] = if state == "selected" { &PICKED } else { &[] };
    let head = Rect::from_min_size(centre.min, Vec2::new(centre.width(), m.px(HEAD_H)));
    pen.hline(head, head.bottom());
    let inner = head.shrink2(Vec2::new(m.space(space::LG), 0.0));
    let mut row = Row::new(middle(inner, m.px(size::CONTROL)), m.space(space::MD));
    let more = row.take_right(m.px(size::CONTROL));
    pen.icon_button(more, Icon::Dots, false);
    let fit = row.take_right(m.px(120.0));
    pen.button(
        fit,
        say(lang, "Ajustar", "Fit"),
        Variant::Secondary,
        Some(Icon::Image),
    );
    let add = row.take_right(m.px(120.0));
    pen.button(
        add,
        say(lang, "Imagens", "Images"),
        Variant::Secondary,
        Some(Icon::Plus),
    );
    pen.strong(
        row.rest,
        say(lang, "Fotos", "Photos"),
        TextRole::Title,
        theme.text.primary,
    );

    let body = Rect::from_min_max(head.left_bottom(), centre.max).shrink(m.space(space::LG));
    let gap = m.space(space::MD);
    let columns = 4;
    let width = (body.width() - gap * (columns - 1) as f32) / columns as f32;
    let step = Vec2::new(
        width + gap,
        width * 9.0 / 16.0 + m.px(size::CAPTION_H) + gap,
    );
    let mut cards = Vec::new();
    for index in 0..COUNT {
        let (column, line) = ((index % columns) as f32, (index / columns) as f32);
        let at = Rect::from_min_size(
            body.min + Vec2::new(step.x * column, step.y * line),
            Vec2::new(width, width * 9.0 / 16.0),
        );
        let (line, border) = if picked.contains(&index) {
            (2.0, theme.accent.base)
        } else {
            (1.0, theme.border.control)
        };
        pen.boxed(at, radius::MD, Color32::BLACK, line, border);
        // An upright photo shows what the fit does: Preencher crops it, Ajustar shows all of it.
        let photo = if index % 3 == 0 {
            Rect::from_center_size(
                at.center(),
                Vec2::new(at.height() * 0.7, at.height() - m.px(6.0)),
            )
        } else {
            at.shrink(m.px(3.0))
        };
        pen.fill(photo, theme.surface.control);
        let caption =
            Rect::from_min_size(at.left_bottom(), Vec2::new(width, m.px(size::CAPTION_H)));
        pen.text(
            caption,
            &(index + 1).to_string(),
            TextRole::Small,
            theme.text.soft,
        );
        cards.push(at);
    }

    let ink = theme.text.primary;
    let soft = theme.text.muted;
    // The tick is the fit in use.
    let modes = [
        say(lang, "     Preencher", "     Fill"),
        say(lang, "✓  Ajustar", "✓  Fit"),
        say(lang, "     Esticar", "     Stretch"),
        "     Original",
    ];
    let with_modes = |first: &[(&'static str, Color32)]| {
        let mut all: Vec<Option<(&str, Color32)>> = first.iter().copied().map(Some).collect();
        all.push(None);
        all.extend(modes.iter().map(|mode| Some((*mode, ink))));
        all
    };
    let every = say(lang, "Todas as 8 imagens", "All 8 images");
    match state {
        "header" => {
            let min = Pos2::new(
                fit.right() - m.px(MENU_W),
                fit.bottom() + m.space(space::XS),
            );
            let _ = pen.menu(min, MENU_W, &with_modes(&[(every, soft)]));
        }
        "selected" => {
            let min = Pos2::new(
                fit.right() - m.px(MENU_W),
                fit.bottom() + m.space(space::XS),
            );
            let first = [
                (
                    say(lang, "●  3 imagens selecionadas", "●  3 selected images"),
                    ink,
                ),
                (say(lang, "○  Todas as 8 imagens", "○  All 8 images"), ink),
            ];
            let _ = pen.menu(min, MENU_W, &with_modes(&first));
        }
        "one-image" => {
            let entries = [
                Some((
                    say(
                        lang,
                        "Ajustar imagem                 ›",
                        "Fit image                           ›",
                    ),
                    ink,
                )),
                None,
                Some((
                    say(lang, "Remover do deck", "Remove from the deck"),
                    theme.tones.danger.fill,
                )),
            ];
            let menu = pen.menu(cards[2].center(), MENU_W, &entries);
            let modes: Vec<_> = modes.iter().map(|mode| Some((*mode, ink))).collect();
            let _ = pen.menu(
                menu.right_top() + Vec2::new(m.space(space::XS), 0.0),
                160.0,
                &modes,
            );
        }
        _ => {
            let row = Pos2::new(
                parts.left.right() - m.px(32.0),
                parts.left.top() + m.px(HEAD_H) + m.px(ROW_H) * (DECK_ROW + 1.0),
            );
            let _ = pen.menu(
                row,
                MENU_W,
                &with_modes(&[(
                    say(lang, "Ajustar todas as imagens", "Fit all the images"),
                    soft,
                )]),
            );
        }
    }
}
