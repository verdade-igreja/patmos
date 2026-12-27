//! Draft for ticket 81: what the first lines of a paste are, and the lines per slide.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use patmos_kit::{TextRole, Variant, radius, size, space};

use super::super::Screen;
use super::pen::{Bar, DESIGN, Pen, Row, bottom_bar, middle, page_head, say, window};
use super::service::{live_rows, lyrics};

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-new-song",
    states: &["author", "no-author", "lyrics-first"],
    frames: DESIGN,
    draw,
};

const LIVE: usize = 2;
const LINE_H: f32 = 20.0;

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let (parts, m) = window(ui, lang, true);
    let mut pen = Pen { ui, m };
    let theme = pen.theme();
    let song = lyrics(lang);
    live_rows(&mut pen, parts.right, &song, LIVE, Some(LIVE + 1), lang);
    let bar = Bar {
        page: true,
        ..Bar::at(parts.left.right())
    };
    bottom_bar(&mut pen, &parts, lang, bar);

    let author = state == "author";
    let first = state == "lyrics-first";
    let body = page_head(
        &mut pen,
        parts.centre,
        say(lang, "Nova música", "New song"),
        lang,
    );
    let foot = Rect::from_min_max(
        Pos2::new(
            body.left(),
            body.bottom() - m.px(size::ROW) - m.space(space::LG),
        ),
        body.max,
    );
    pen.hline(foot, foot.top());
    let mut row = Row::new(
        middle(
            foot.shrink2(Vec2::new(m.space(space::LG), 0.0)),
            m.px(size::CONTROL),
        ),
        m.space(space::MD),
    );
    let at = row.take_right(m.px(260.0));
    let save = say(
        lang,
        "Salvar e adicionar em Louvor",
        "Save and add to Singing",
    );
    pen.keyed(at, save, Variant::Default, None, None, true);
    let at = row.take_right(m.px(112.0));
    let only = say(lang, "Só salvar", "Just save");
    pen.button(at, only, Variant::Secondary, None);
    let hint = say(lang, "Esc descarta.", "Esc discards.");
    pen.text(row.rest, hint, TextRole::Small, theme.text.muted);

    let work = Rect::from_min_max(body.min, Pos2::new(body.right(), foot.top()))
        .shrink(m.space(space::LG));
    let gap = m.space(space::XL);
    let left_w = (work.width() - gap) * 0.47;
    let left = Rect::from_min_size(work.min, Vec2::new(left_w, work.height()));
    let right = Rect::from_min_max(Pos2::new(left.right() + gap, work.top()), work.max);

    let caption = m.px(size::CAPTION_H) + m.space(space::XS);
    let head = Rect::from_min_size(left.min, Vec2::new(left.width(), m.px(size::CAPTION_H)));
    let paste = say(lang, "1   COLE A LETRA", "1   PASTE THE LYRICS");
    pen.strong(head, paste, TextRole::Caption, theme.text.soft);
    let area = Rect::from_min_max(left.min + Vec2::new(0.0, caption), left.max);
    pen.boxed(
        area,
        radius::MD,
        theme.surface.control,
        1.0,
        theme.border.control,
    );
    let lines = pasted(state, lang);
    for (index, line) in lines.iter().enumerate() {
        let at = Rect::from_min_size(
            area.min
                + Vec2::splat(m.space(space::MD))
                + Vec2::new(0.0, index as f32 * m.px(LINE_H)),
            Vec2::new(area.width() - m.space(space::MD) * 2.0, m.px(LINE_H)),
        );
        // The lines that are not lyrics carry what they were taken as.
        let taken = match index {
            0 if !first => Some(say(lang, "Título", "Title")),
            1 if author => Some(say(lang, "Autor", "Author")),
            _ => None,
        };
        let ink = if taken.is_some() {
            theme.text.muted
        } else {
            theme.text.primary
        };
        pen.text(at, line, TextRole::Body, ink);
        if let Some(word) = taken {
            let _ = pen.tag(at.right_top(), word, theme.accent.light, theme.accent.base);
        }
    }

    let mut y = right.top();
    let mut line = |height: f32| {
        let at = Rect::from_min_size(Pos2::new(right.left(), y), Vec2::new(right.width(), height));
        y += height;
        at
    };
    let head = line(caption);
    let check = say(lang, "2   CONFIRA", "2   CHECK");
    pen.strong(head, check, TextRole::Caption, theme.text.soft);
    let toggles = line(m.px(size::CONTROL));
    let mut row = Row::new(toggles, m.space(space::MD));
    let half = (toggles.width() - m.space(space::MD)) * 0.5;
    let title_on = say(lang, "Título na 1ª linha", "Title on line 1");
    let at = row.take(half);
    pen.switch(at, title_on, !first, true);
    let author_on = say(lang, "Autor na 2ª linha", "Author on line 2");
    let at = row.take(half);
    pen.switch(at, author_on, author, !first);
    let _ = line(m.space(space::XS));
    let labels = line(m.px(size::CAPTION_H));
    let fields = line(m.px(size::CONTROL));
    let mut names = Row::new(labels, m.space(space::MD));
    let mut boxes = Row::new(fields, m.space(space::MD));
    let title = if first {
        lines[0]
    } else {
        pasted("author", lang)[0]
    };
    let who = if author { lines[1] } else { "" };
    let optional = say(lang, "Opcional", "Optional");
    for (name, text) in [
        (say(lang, "Título", "Title"), title),
        (say(lang, "Autor", "Author"), who),
    ] {
        let at = names.take(half);
        pen.strong(at, name, TextRole::Caption, theme.text.soft);
        let at = boxes.take(half);
        pen.field(at, text, optional, false);
    }
    let _ = line(m.space(space::LG));
    let split = line(m.px(size::CONTROL));
    let mut row = Row::new(split, m.space(space::MD));
    let label = row.take(m.px(104.0));
    let name = say(lang, "Linhas por slide", "Lines per slide");
    pen.strong(label, name, TextRole::Caption, theme.text.soft);
    let labels = [say(lang, "Estrofe", "Stanza"), "1", "2", "3", "4"];
    let mut at = patmos_kit::place(pen.ui, row.rest, "split");
    let spec = patmos_kit::Segmented {
        labels: &labels,
        selected: 2,
        enabled: true,
        width: row.rest.width() / m.scale,
    };
    let _ = patmos_kit::segmented(&mut at, m, "split", spec);
    let _ = line(m.space(space::MD));
    let rest = Rect::from_min_max(Pos2::new(right.left(), y), right.max);
    preview(&mut pen, rest, &slides(state, lang), lang);
}

fn pasted(state: &str, lang: &str) -> Vec<&'static str> {
    let words = if lang == "en" {
        [
            "The wind opens the door",
            "and the house is at peace",
            "A light on the table",
            "waits for who will come",
            "Sing, house, sing",
            "the day has come",
            "Bread in the middle",
            "and room for two",
        ]
    } else {
        [
            "O vento abre a porta",
            "e a casa fica em paz",
            "Uma luz na mesa",
            "espera quem chegar",
            "Canta, casa, canta",
            "o dia já chegou",
            "Pão no meio da sala",
            "e lugar para os dois",
        ]
    };
    let mut lines = match state {
        "author" => vec![
            say(lang, "Casa aberta", "Open house"),
            say(lang, "Banda do Pátio", "Courtyard Band"),
            "",
        ],
        "no-author" => vec![say(lang, "Casa aberta", "Open house"), ""],
        _ => vec![],
    };
    lines.extend(&words[..4]);
    lines.extend(["", say(lang, "Refrão:", "Chorus:")]);
    lines.extend(&words[4..]);
    lines
}

fn slides(state: &str, lang: &str) -> Vec<(&'static str, [&'static str; 2])> {
    let all = pasted(state, lang);
    let start = match state {
        "author" => 3,
        "no-author" => 2,
        _ => 0,
    };
    let verse = say(lang, "Verso 1", "Verse 1");
    let chorus = say(lang, "Refrão", "Chorus");
    let at = |from: usize| [all[start + from], all[start + from + 1]];
    vec![
        (verse, at(0)),
        (verse, at(2)),
        (chorus, at(6)),
        (chorus, at(8)),
    ]
}

fn preview(pen: &mut Pen<'_>, rect: Rect, slides: &[(&str, [&str; 2])], lang: &str) {
    let theme = pen.theme();
    let m = pen.m;
    let gap = m.space(space::MD);
    let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), m.px(size::CAPTION_H)));
    let text = say(lang, "FICA ASSIM  ·  4 SLIDES", "HOW IT LOOKS  ·  4 SLIDES");
    pen.strong(head, text, TextRole::Caption, theme.text.soft);
    let columns = if rect.width() > m.px(480.0) { 3.0 } else { 2.0 };
    let width = (rect.width() - gap * (columns - 1.0)) / columns;
    let height = width * 9.0 / 16.0;
    let step = m.px(size::CAPTION_H) + height + m.space(space::SM);
    for (index, (section, lines)) in slides.iter().enumerate() {
        let (row, column) = (index / columns as usize, index % columns as usize);
        let name = Rect::from_min_size(
            Pos2::new(
                rect.left() + column as f32 * (width + gap),
                head.bottom() + m.space(space::XS) + row as f32 * step,
            ),
            Vec2::new(width, m.px(size::CAPTION_H)),
        );
        let text = format!("{} · {section}", index + 1);
        pen.strong(name, &text, TextRole::Caption, theme.text.muted);
        let at = Rect::from_min_size(name.left_bottom(), Vec2::new(width, height));
        pen.boxed(at, radius::SM, Color32::BLACK, 1.0, theme.border.control);
        let words = middle(at, m.px(size::ROW));
        for (number, line) in lines.iter().enumerate() {
            let at = Rect::from_min_size(
                words.min + Vec2::new(0.0, number as f32 * words.height() * 0.5),
                Vec2::new(words.width(), words.height() * 0.5),
            );
            pen.centred(at, line, TextRole::Body, theme.text.primary);
        }
    }
}
