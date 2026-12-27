//! Draft for ticket 40: "Tudo pronto?" before the service.

use eframe::egui::{self, Pos2, Rect, Vec2};
use patmos_kit::{Elevation, Icon, TextRole, Variant, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, DESIGN, HEAD_H, Pen, Row, bottom_bar, middle, page_head, say, window};
use super::service::{FOLDED_H, fundos, live_rows, lyrics, song_centre};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-ready",
    states: &["good", "problems", "list", "sound-test"],
    frames: DESIGN,
    draw,
};

const LIVE: usize = 2;
/// The line over the checklist. It is always there, so nothing moves when a problem shows up.
const LINE_H: f32 = 32.0;
/// A run-order row, and the first one's top, as in `view/run_order.rs`.
const ROW_H: f32 = 35.0;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, true);
    let mut pen = Pen { ui, m };
    let theme = pen.theme();
    let song = lyrics(lang);
    let sound = state == "sound-test";
    let mut centre = parts.centre;
    let mut right = parts.right;
    if sound {
        sound_page(&mut pen, centre, lang);
    } else {
        centre.max.y -= m.px(FOLDED_H);
        right.max.y -= m.px(FOLDED_H);
        song_centre(&mut pen, centre, &song, LIVE, Some(LIVE + 1), false, lang);
        let below = Rect::from_min_max(
            centre.left_bottom(),
            Pos2::new(parts.window.right(), parts.bottom.top()),
        );
        fundos(&mut pen, below, false, lang);
    }
    live_rows(&mut pen, right, &song, LIVE, Some(LIVE + 1), lang);
    let bar = Bar {
        page: sound,
        ..Bar::at(parts.left.right())
    };
    bottom_bar(&mut pen, &parts, lang, bar);

    let bad = matches!(state, "problems" | "list");
    let line = Rect::from_min_max(
        Pos2::new(parts.left.left(), parts.left.bottom() - m.px(LINE_H)),
        parts.left.max,
    );
    pen.fill(line, theme.surface.bg);
    pen.hline(line, line.top());
    let mut row = Row::new(
        line.shrink2(Vec2::new(m.space(space::LG), 0.0)),
        m.space(space::SM),
    );
    let mark = row.take(m.px(size::ICON));
    if bad {
        pen.icon(mark, Icon::Warning, theme.black_text);
        let caret = row.take_right(m.px(size::ICON));
        pen.icon(caret, Icon::CaretUp, theme.text.soft);
        let text = say(lang, "2 itens com problema", "2 items with a problem");
        pen.strong(row.rest, text, TextRole::Small, theme.text.primary);
        for index in [2.0, 3.0] {
            let at = Rect::from_min_size(
                Pos2::new(
                    parts.left.right() - m.px(60.0),
                    parts.left.top() + m.px(HEAD_H) + m.px(ROW_H) * index + m.space(space::XS),
                ),
                Vec2::new(m.px(size::ICON), m.px(size::CONTROL)),
            );
            pen.icon(at, Icon::Warning, theme.black_text);
        }
    } else {
        pen.icon(mark, Icon::CheckCircle, theme.status.good);
        let text = say(lang, "Tudo pronto", "All ready");
        pen.text(row.rest, text, TextRole::Small, theme.text.soft);
    }
    if state == "list" {
        list(&mut pen, line, lang);
    }
}

fn list(pen: &mut Pen<'_>, line: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let row_h = m.px(52.0);
    let size = Vec2::new(
        m.px(520.0),
        row_h * 2.0 + m.px(size::ROW) + m.space(space::MD),
    );
    let at = Rect::from_min_size(
        Pos2::new(line.left() + m.space(space::XS), line.top() - size.y),
        size,
    );
    pen.sheet(at, Elevation::Raised);
    let inner = at.shrink2(Vec2::new(m.space(space::LG), 0.0));
    let head = Rect::from_min_size(inner.min, Vec2::new(inner.width(), m.px(size::ROW)));
    let title = say(lang, "Antes do culto", "Before the service");
    pen.strong(head, title, TextRole::Body, theme.text.primary);
    let again = Rect::from_min_max(
        Pos2::new(
            head.right() - m.px(140.0),
            head.center().y - m.px(size::CONTROL_SM) * 0.5,
        ),
        Pos2::new(head.right(), head.center().y + m.px(size::CONTROL_SM) * 0.5),
    );
    let word = say(lang, "Conferir de novo", "Check again");
    pen.button(again, word, Variant::Ghost, None);
    let problems = [
        (
            say(lang, "Recado", "Message"),
            say(
                lang,
                "O vídeo recado.mp4 não está mais na pasta.",
                "The video message.mp4 is not in its folder.",
            ),
            say(lang, "Escolher o arquivo…", "Choose the file…"),
        ),
        (
            say(lang, "Fotos", "Photos"),
            say(
                lang,
                "2 das 8 imagens não abrem.",
                "2 of the 8 pictures do not open.",
            ),
            say(lang, "Abrir o item", "Open the item"),
        ),
    ];
    for (index, (name, reason, fix)) in problems.iter().enumerate() {
        let at = Rect::from_min_size(
            Pos2::new(inner.left(), head.bottom() + row_h * index as f32),
            Vec2::new(inner.width(), row_h),
        );
        pen.hline(at, at.top());
        let mut row = Row::new(at, m.space(space::MD));
        let mark = row.take(m.px(size::ICON));
        pen.icon(mark, Icon::Warning, theme.black_text);
        let button = middle(row.take_right(m.px(160.0)), m.px(size::CONTROL_SM));
        pen.button(button, fix, Variant::Secondary, None);
        let text = middle(row.rest, m.px(size::ROW));
        let half = Vec2::new(text.width(), text.height() * 0.5);
        let name_at = Rect::from_min_size(text.min, half);
        pen.strong(name_at, name, TextRole::Body, theme.text.primary);
        let note = name_at.translate(Vec2::new(0.0, half.y));
        pen.text(note, reason, TextRole::Small, theme.text.muted);
    }
}

fn sound_page(pen: &mut Pen<'_>, rect: Rect, lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let body = page_head(pen, rect, say(lang, "Som", "Sound"), lang).shrink(m.space(space::LG));
    let width = body.width().min(m.px(640.0));
    let caption = Rect::from_min_size(body.min, Vec2::new(width, m.px(size::CAPTION_H)));
    pen.strong(
        caption,
        say(lang, "Saída", "Output"),
        TextRole::Caption,
        theme.text.soft,
    );
    let devices = [
        say(lang, "Padrão do sistema", "System default"),
        say(lang, "HDMI da TV", "TV over HDMI"),
        say(lang, "Mesa de som", "Mixing desk"),
    ];
    let top = caption.bottom() + m.space(space::XS);
    for (index, name) in devices.iter().enumerate() {
        let at = Rect::from_min_size(
            Pos2::new(body.left(), top + index as f32 * m.px(size::ROW)),
            Vec2::new(width, m.px(size::CONTROL)),
        );
        let on = index == 2;
        let (fill, border) = if on {
            (theme.accent.bg, theme.accent.base)
        } else {
            (theme.surface.card, theme.border.subtle)
        };
        pen.boxed(at, radius::MD, fill, 1.0, border);
        let text = at.shrink2(Vec2::new(m.space(space::MD), 0.0));
        pen.text(text, name, TextRole::Body, theme.text.primary);
    }
    let foot = Rect::from_min_size(
        Pos2::new(
            body.left(),
            top + m.px(size::ROW) * 3.0 + m.space(space::MD),
        ),
        Vec2::new(width, m.px(size::CONTROL)),
    );
    let mut row = Row::new(foot, m.space(space::LG));
    let test = row.take(m.px(140.0));
    let word = say(lang, "Testar som", "Test the sound");
    pen.button(test, word, Variant::Secondary, Some(Icon::Play));
    let note = say(
        lang,
        "Toca um som curto na saída escolhida. O volume é o do culto.",
        "Plays a short sound on the chosen output, at the service's volume.",
    );
    pen.text(row.rest, note, TextRole::Small, theme.text.muted);
}
