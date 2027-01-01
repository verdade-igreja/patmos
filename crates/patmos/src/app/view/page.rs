//! A page over the middle column: the centre and the fundos strip, between the run order and
//! the right column, under the top bar and over the bottom bar.
//!
//! A page has a header ([`HEADER_H`]: "Voltar", a short divider and the title, a line under it),
//! a body, and a foot ([`FOOT_H`], a line over it) when the page has one. "Voltar" and Esc close
//! the page; the run order and the right column keep working while it is open. See
//! `docs/design/05-song/notes.md`.

use eframe::egui::{self, Align2, Pos2, Rect, Stroke, Vec2};
use patmos_kit::{Button, Icon, Metrics, TextRole, ThemeExt, Variant, Width};

use crate::i18n::Tr;

use patmos_core::RemoteBlock;

pub(super) const HEADER_H: f32 = 48.0;
pub(super) const FOOT_H: f32 = 52.0;
/// "Voltar" with its caret and the key cap "Esc", wide enough for "Voltar" and "Back".
const BACK_W: f32 = 136.0;
pub(super) const UNDO_KEY: &str = if cfg!(target_os = "macos") {
    "⌘ Z"
} else {
    "Ctrl Z"
};
/// Half the height of the divider after "Voltar".
const DIVIDER_HALF: f32 = 12.0;

/// What a page in the centre shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Page {
    /// The song page: one version of a song, its lyrics, arrangement and slides. It saves by
    /// itself.
    Song,
    /// "Nova música": paste the lyrics, check them, save.
    NewSong,
    /// "Aparência da letra": the text models. It saves by itself.
    TextLook,
    /// Every shortcut, F1. It only shows.
    Shortcuts,
    /// "Comparar": the lyrics in Patmos beside Emet's.
    Compare,
    /// "Editar" on a picture or a video. It saves by itself.
    EditFile,
    /// "Editar" on slides. It saves by itself.
    EditDeck,
    /// "Editar" on a fundo animado. It saves by itself.
    EditFundo,
}

impl Page {
    /// Every page. The phone-block test walks it.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 8] = [
        Self::Song,
        Self::NewSong,
        Self::TextLook,
        Self::Shortcuts,
        Self::Compare,
        Self::EditFile,
        Self::EditDeck,
        Self::EditFundo,
    ];

    /// What this page blocks for the phone. No wildcard arm: a new page does not compile until
    /// it is decided. Both pages edit library data.
    pub(crate) fn remote_block(self) -> RemoteBlock {
        match self {
            Self::Song
            | Self::NewSong
            | Self::TextLook
            | Self::Compare
            | Self::EditFile
            | Self::EditDeck
            | Self::EditFundo => RemoteBlock::Editing,
            Self::Shortcuts => RemoteBlock::None,
        }
    }

    /// Every page has the foot: what was saved, and "Pronto".
    pub(super) fn has_foot(self) -> bool {
        match self {
            Self::Song | Self::NewSong | Self::TextLook | Self::Compare => true,
            Self::Shortcuts | Self::EditFile | Self::EditDeck | Self::EditFundo => false,
        }
    }
}

/// The amber tag of an edit that shows on the church screen, at the left of `area`.
pub(super) fn air_tag(ui: &egui::Ui, area: Rect, metrics: Metrics, label: &str) {
    let theme = ui.theme();
    let font = metrics.strong(TextRole::Caption);
    let pad = metrics.space(patmos_kit::space::MD);
    let text = patmos_kit::ellipsize(ui, label, font.clone(), area.width() - pad * 2.0);
    let width = ui
        .painter()
        .layout_no_wrap(text.clone(), font.clone(), theme.surface.bg)
        .size()
        .x
        + pad * 2.0;
    let height = metrics.px(patmos_kit::size::CONTROL_SM);
    let rect = Rect::from_min_size(
        Pos2::new(area.left(), area.center().y - height / 2.0),
        Vec2::new(width.min(area.width()), height),
    );
    ui.painter()
        .rect_filled(rect, metrics.radius(patmos_kit::radius::SM), theme.emphasis);
    patmos_kit::paint_text(
        ui,
        rect,
        &text,
        font,
        theme.surface.bg,
        Align2::CENTER_CENTER,
    );
}

/// The page's three bands. A page without a foot has a zero foot at the bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Parts {
    pub header: Rect,
    pub body: Rect,
    pub foot: Rect,
}

/// The header, the body and the foot of a page in `rect`. A function of the rectangle, the
/// scale and whether the page has a foot, never of what the page shows.
pub(super) fn parts(rect: Rect, metrics: Metrics, foot: bool) -> Parts {
    let header_h = metrics.px(HEADER_H).min(rect.height().max(0.0));
    let header = Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_h));
    let foot_h = if foot {
        metrics.px(FOOT_H).min((rect.height() - header_h).max(0.0))
    } else {
        0.0
    };
    let foot = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - foot_h), rect.max);
    let body = Rect::from_min_max(header.left_bottom(), Pos2::new(rect.right(), foot.top()));
    Parts { header, body, foot }
}

/// Where the title of a page over `rect` starts: right of "Voltar" and the divider, as
/// [`frame_with`] draws them. A page with a control in its header fits its title in between.
pub(super) fn title_left(rect: Rect, metrics: Metrics) -> f32 {
    rect.left()
        + metrics.space(patmos_kit::space::LG)
        + metrics.px(BACK_W)
        + metrics.space(patmos_kit::space::MD)
        + metrics.space(patmos_kit::space::LG)
}

/// What the frame of a page gives back.
pub(super) struct Framed {
    pub parts: Parts,
    /// "Voltar" was pressed.
    pub back: bool,
    /// "Desfazer" was pressed.
    pub undo: bool,
    /// Where the title starts, right of the divider.
    pub title_left: f32,
}

/// Paints the page's ground, its header ("Voltar", the divider, the title) and the lines under
/// the header and over the foot. The caller draws the body and the foot.
pub(super) fn frame(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: Page,
    title: &str,
) -> Framed {
    let back = back_words(page);
    framed(ui, rect, metrics, tr, page.has_foot(), None, (back, title))
}

/// A page opened from the library goes back to it by name.
fn back_words(page: Page) -> &'static str {
    match page {
        Page::EditFile | Page::EditDeck | Page::EditFundo => "edit-file-back",
        _ => "page-back",
    }
}

/// [`frame`] for a page that edits: "Desfazer" sits beside "Voltar", dimmed while there is
/// nothing to take back.
pub(super) fn frame_editing(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    page: Page,
    can_undo: bool,
    title: &str,
) -> Framed {
    let back = back_words(page);
    framed(
        ui,
        rect,
        metrics,
        tr,
        page.has_foot(),
        Some(can_undo),
        (back, title),
    )
}

/// [`frame`] for a page that is not a [`Page`]: a topic of the menu (the library, Roteiro,
/// Configurações) drawn in the middle column.
pub(super) fn frame_with(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    foot: bool,
    can_undo: Option<bool>,
    title: &str,
) -> Framed {
    framed(ui, rect, metrics, tr, foot, can_undo, ("page-back", title))
}

/// [`frame_with`] with the words of its way back.
fn framed(
    ui: &mut egui::Ui,
    rect: Rect,
    metrics: Metrics,
    tr: &Tr,
    foot: bool,
    can_undo: Option<bool>,
    (back_words, title): (&str, &str),
) -> Framed {
    let parts = parts(rect, metrics, foot);
    let theme = ui.theme();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0, theme.surface.bg);
    let edge = Stroke::new(1.0, theme.border.subtle);
    if parts.header.height() > 0.0 {
        painter.hline(parts.header.x_range(), parts.header.bottom() - 0.5, edge);
    }
    if parts.foot.height() > 0.0 {
        painter.hline(parts.foot.x_range(), parts.foot.top() + 0.5, edge);
    }
    let header = parts.header;
    let pad = metrics.space(patmos_kit::space::LG);
    let control = metrics.px(patmos_kit::size::CONTROL);
    let back_rect = Rect::from_min_size(
        Pos2::new(header.left() + pad, header.center().y - control / 2.0),
        Vec2::new(metrics.px(BACK_W), control),
    );
    let label = tr.t(back_words);
    let mut child = patmos_kit::place(ui, back_rect, "page-back");
    child.set_clip_rect(rect);
    let back = Button::new(&label)
        .variant(Variant::Secondary)
        .icon(Icon::CaretLeft)
        .key("Esc")
        .width(Width::Fill)
        .show(&mut child, metrics, "page-back")
        .intent
        .is_some();
    let mut right = back_rect.right();
    let mut undo = false;
    if let Some(enabled) = can_undo {
        let undo_rect = Rect::from_min_size(
            Pos2::new(
                right + metrics.space(patmos_kit::space::SM),
                back_rect.top(),
            ),
            back_rect.size(),
        );
        let label = tr.t("undo");
        let mut child = patmos_kit::place(ui, undo_rect, "page-undo");
        child.set_clip_rect(rect);
        undo = Button::new(&label)
            .variant(Variant::Secondary)
            .key(UNDO_KEY)
            .enabled(enabled)
            .width(Width::Fill)
            .show(&mut child, metrics, "page-undo")
            .intent
            .is_some()
            && enabled;
        right = undo_rect.right();
    }
    let x = right + metrics.space(patmos_kit::space::MD);
    let half = metrics.px(DIVIDER_HALF);
    painter.vline(
        x,
        header.center().y - half..=header.center().y + half,
        Stroke::new(1.0, theme.border.subtle),
    );
    let x = x + metrics.space(patmos_kit::space::LG);
    let title_rect = Rect::from_min_max(
        Pos2::new(x, header.top()),
        Pos2::new((header.right() - pad).max(x), header.bottom()),
    );
    let title_painter = ui.painter_at(title_rect);
    let galley = title_painter.layout_no_wrap(
        title.to_owned(),
        metrics.strong(TextRole::Title),
        theme.text.primary,
    );
    let at = Align2::LEFT_CENTER
        .anchor_size(title_rect.left_center(), galley.size())
        .min;
    title_painter.galley(at, galley, theme.text.primary);
    Framed {
        parts,
        back,
        undo,
        title_left: x,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
    }

    #[test]
    fn the_bands_tile_the_page_and_the_foot_is_the_only_choice() {
        let rect = at(252.0, 36.0, 724.0, 612.0);
        let metrics = Metrics::new(1.0);
        let with = parts(rect, metrics, true);
        assert_eq!(with.header, at(252.0, 36.0, 724.0, 48.0));
        assert_eq!(with.body, at(252.0, 84.0, 724.0, 512.0));
        assert_eq!(with.foot, at(252.0, 596.0, 724.0, 52.0));
        let without = parts(rect, metrics, false);
        assert_eq!(without.header, with.header);
        assert_eq!(without.body, at(252.0, 84.0, 724.0, 564.0));
        assert_eq!(without.foot.height(), 0.0);
        assert_eq!(without.foot.bottom(), rect.bottom());
    }

    #[test]
    fn a_tiny_page_keeps_its_bands_inside() {
        let rect = at(0.0, 0.0, 300.0, 60.0);
        let got = parts(rect, Metrics::new(1.0), true);
        assert_eq!(got.header.height(), 48.0);
        assert_eq!(got.foot.height(), 12.0);
        assert_eq!(got.body.height(), 0.0);
    }
}
