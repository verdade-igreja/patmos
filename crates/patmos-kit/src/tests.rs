//! Headless widget tests. No GPU: egui lays the widgets out in memory.

use std::path::Path;

use egui::{self, Color32, Pos2};

use super::Response;
use super::gallery::{Gallery, Language as GalleryLanguage, Page};
use super::tokens::{size, space};
use super::{
    Accent, BUTTON_W, Borders, ChoiceGrid, ChoiceIntent, Kinds, KindsIntent, Metrics, Notice,
    NoticeIntent, NoticeTone, SWATCH, SegmentIntent, Segmented, Slider, SliderIntent, Status,
    Surface, SwatchIntent, Swatches, Switch, SwitchIntent, TextColors, Theme, ToneSlots, Tones,
    apply_style, apply_theme, choice_grid, color_from_rgba, kinds, notice, position_bar, segmented,
    slider, swatches, switch,
};
use super::{Field, Icon, IconButton, TextInput, edit_in, text_input};
use super::{PositionBar, PositionBarIntent};

const LONG: &str = "Uma frase longa demais para caber neste controle sem reticências";

/// The nodes one frame gives a screen reader.
fn tree(paint: impl FnMut(&mut egui::Ui)) -> Vec<egui::accesskit::Node> {
    let ctx = egui::Context::default();
    styled(&ctx);
    ctx.enable_accesskit();
    let mut output = ctx.run_ui(egui::RawInput::default(), paint);
    let update = output.platform_output.accesskit_update.take();
    output.drop_without_applying_deltas();
    let update = update.expect("tree");
    update.nodes.into_iter().map(|(_, node)| node).collect()
}

#[test]
fn a_screen_reader_gets_names_from_tips_captions_and_hints() {
    use egui::accesskit::{Role, Toggled};

    let metrics = Metrics::new(1.0);
    let mut name = String::from("Ana");
    let mut search = String::new();
    let nodes = tree(|ui| {
        let _ = IconButton::new(Icon::Dots, "Opções do item").show(ui, metrics, "dots");
        let _ = switch(
            ui,
            metrics,
            "switch",
            Switch {
                label: "Repetir",
                on: true,
                enabled: true,
                width: 200.0,
            },
        );
        let field = Field {
            label: "Nome",
            ..Field::default()
        };
        field.show(ui, metrics, "name", 200.0, size::CONTROL, |ui, rect, _| {
            let _ = edit_in(ui, metrics, rect, input(&mut name, "Como se chama"));
        });
        let _ = text_input(ui, metrics, "search", input(&mut search, "Buscar música"));
    });
    let named = |label: &str| {
        nodes
            .iter()
            .find(|node| node.label() == Some(label))
            .unwrap_or_else(|| panic!("nothing is named {label}"))
    };
    assert_eq!(named("Opções do item").role(), Role::Button);
    assert_eq!(named("Repetir").role(), Role::CheckBox);
    assert_eq!(named("Repetir").toggled(), Some(Toggled::True));
    // The caption wins over the hint, and what is typed stays the value.
    assert_eq!(named("Nome").value(), Some("Ana"));
    assert_eq!(named("Buscar música").role(), Role::TextInput);
}

fn input<'a>(text: &'a mut String, hint: &'a str) -> TextInput<'a> {
    TextInput {
        text,
        hint,
        enabled: true,
        on: false,
        width: 200.0,
        password: false,
        number: false,
        focus: false,
        select_all: false,
        invalid: false,
    }
}

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    label: &'static str,
    on: bool,
    enabled: bool,
}

const IDLE: Case = Case {
    name: "idle",
    label: "Ok",
    on: false,
    enabled: true,
};
const LIT: Case = Case {
    name: "on",
    label: "Ok",
    on: true,
    enabled: true,
};
const DISABLED: Case = Case {
    name: "disabled",
    label: "Ok",
    on: false,
    enabled: false,
};
const LONG_CASE: Case = Case {
    name: "long",
    label: LONG,
    on: false,
    enabled: true,
};
const CASES: [Case; 4] = [IDLE, LIT, DISABLED, LONG_CASE];

/// The app style with the hover fade off, so a state change paints its final colour at once.
fn styled(ctx: &egui::Context) {
    apply_style(ctx);
    ctx.all_styles_mut(|style| style.animation_time = 0.0);
}

fn screen() -> egui::Vec2 {
    egui::vec2(1280.0, 680.0)
}

fn assert_close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() <= 1.0, "{actual} vs {expected}");
}

fn run<T>(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    paint: impl FnOnce(&mut egui::Ui) -> T,
) -> T {
    let mut paint = Some(paint);
    let mut result = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            events,
            ..Default::default()
        },
        |ui| {
            if let Some(paint) = paint.take() {
                result = Some(paint(ui));
            }
        },
    )
    .drop_without_applying_deltas();
    result.expect("the test ui ran")
}

fn show<T>(paint: impl FnOnce(&mut egui::Ui) -> T) -> T {
    let ctx = egui::Context::default();
    styled(&ctx);
    run(&ctx, Vec::new(), paint)
}

fn run_mut<T>(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    paint: &mut impl FnMut(&mut egui::Ui) -> T,
) -> T {
    let mut result = None;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            events,
            ..Default::default()
        },
        |ui| {
            result = Some(paint(ui));
        },
    )
    .drop_without_applying_deltas();
    result.expect("the test ui ran")
}

fn pointer_click(pos: Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn show_shapes<T>(paint: impl FnOnce(&mut egui::Ui) -> T) -> (T, Vec<egui::epaint::ClippedShape>) {
    let ctx = egui::Context::default();
    styled(&ctx);
    let mut paint = Some(paint);
    let mut result = None;
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            ..Default::default()
        },
        |ui| {
            if let Some(paint) = paint.take() {
                result = Some(paint(ui));
            }
        },
    );
    let shapes = output.shapes.clone();
    output.drop_without_applying_deltas();
    (result.expect("the test ui ran"), shapes)
}

fn body_colors(
    shapes: &[egui::epaint::ClippedShape],
    rect: egui::Rect,
) -> (egui::Color32, egui::Color32) {
    for clipped in shapes {
        let egui::Shape::Rect(shape) = &clipped.shape else {
            continue;
        };
        let center = (shape.rect.center() - rect.center()).length() < 1.0;
        let size = (shape.rect.width() - rect.width()).abs() < 1.0
            && (shape.rect.height() - rect.height()).abs() < 1.0;
        if center && size {
            return (shape.fill, shape.stroke.color);
        }
    }
    panic!("no button body at {rect:?}");
}

fn poke<T>(mut paint: impl FnMut(&mut egui::Ui) -> T, aim: impl Fn(&T) -> Pos2) -> T {
    let ctx = egui::Context::default();
    styled(&ctx);
    let first = run_mut(&ctx, Vec::new(), &mut paint);
    let pos = aim(&first);
    run_mut(&ctx, pointer_click(pos), &mut paint)
}

fn stable<T: PartialEq + std::fmt::Debug>(mut paint: impl FnMut(&mut egui::Ui, &Case) -> T) -> T {
    let mut first = None;
    for case in CASES {
        let got = show(|ui| paint(ui, &case));
        match &first {
            None => first = Some(got),
            Some(expected) => assert_eq!(&got, expected, "state {}", case.name),
        }
    }
    first.expect("a state")
}

fn labels(case: &Case) -> Vec<&str> {
    if case.name == "long" {
        vec![case.label, case.label, case.label]
    } else {
        vec!["Voltar ao fundo", "Repetir", "Manter"]
    }
}

#[test]
fn scale_is_clamped_to_the_design_range() {
    assert_eq!(Metrics::new(2.0).scale, 1.5);
    assert_eq!(Metrics::new(0.1).scale, 0.75);
    assert_eq!(Metrics::new(f32::NAN).scale, 1.5);
    assert_eq!(Metrics::new(0.75).px(32.0), 24.0);
}

#[test]
fn keyboard_zoom_is_off() {
    let ctx = egui::Context::default();
    styled(&ctx);
    assert!(!ctx.options(|options| options.zoom_with_keyboard));
}

/// Ticket 17 guard: a colour is written in [`Theme::patmos`] and nowhere else. Kit code
/// reads a slot (`ui.theme().surface.card`); the old colour consts and hex literals must not return.
#[test]
fn colours_are_read_from_the_theme_not_from_consts_or_literals() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rust(&src, &mut files);
    assert!(files.len() >= 15, "expected the sources, found {files:?}");
    // The module paths and const names the palette used to be read from.
    let banned = [
        concat!("surface", "::"),
        concat!("tokens::", "text::"),
        concat!("kit::", "text::"),
        concat!("tokens::", "border::"),
        concat!("kit::", "border::"),
        concat!("kit::", "ACCENT"),
        concat!("tokens::", "ACCENT"),
        concat!("_", "FILL"),
        concat!("CHOICE", "_"),
        concat!("SAVE", "_"),
        concat!("DANGER", "_"),
        concat!("CLOSE", "_FILL"),
        concat!("CLOSE", "_TEXT"),
        concat!("BLACK", "_TEXT"),
        concat!("WARM", "_FILL"),
        concat!("DROP", "_TINT"),
        concat!("CHECK", "_EMPTY"),
        concat!("Color32::from_", "rgb("),
    ];
    let mut found = Vec::new();
    for path in files {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // The theme file is the one place a colour is written. Test modules may build one.
        if name == "theme.rs" || name == "tests.rs" {
            continue;
        }
        // A Windows checkout has CRLF line ends.
        let source = std::fs::read_to_string(&path)
            .expect("read source")
            .replace("\r\n", "\n");
        let code = source
            .split("#[cfg(test)]\nmod tests")
            .next()
            .unwrap_or(&source);
        for (number, line) in code.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for word in banned {
                if line.contains(word) {
                    found.push(format!("{}:{}: {word}", path.display(), number + 1));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "colours read outside Theme::patmos():\n{}",
        found.join("\n")
    );
}

/// The palette inverted and made light: every slot differs from [`Theme::patmos`].
fn inverted() -> Theme {
    let inv = |c: Color32| {
        let [r, g, b, a] = c.to_array();
        Color32::from_rgba_unmultiplied(255 - r, 255 - g, 255 - b, a)
    };
    let slots = |s: ToneSlots| ToneSlots {
        fill: inv(s.fill),
        hover: inv(s.hover),
        outline: s.outline.map(inv),
        text: inv(s.text),
    };
    let p = Theme::patmos();
    Theme {
        dark: false,
        surface: Surface {
            bg: inv(p.surface.bg),
            panel: inv(p.surface.panel),
            card: inv(p.surface.card),
            control: inv(p.surface.control),
            hover: inv(p.surface.hover),
            backdrop: inv(p.surface.backdrop),
            keycap: inv(p.surface.keycap),
            keycap_dim: inv(p.surface.keycap_dim),
            keycap_press: inv(p.surface.keycap_press),
            scrim_soft: inv(p.surface.scrim_soft),
            scrim: inv(p.surface.scrim),
            scrim_strong: inv(p.surface.scrim_strong),
            caption_plate: inv(p.surface.caption_plate),
        },
        text: TextColors {
            primary: inv(p.text.primary),
            soft: inv(p.text.soft),
            muted: inv(p.text.muted),
            step: inv(p.text.step),
            disabled: inv(p.text.disabled),
        },
        border: Borders {
            subtle: inv(p.border.subtle),
            control: inv(p.border.control),
            focus: inv(p.border.focus),
        },
        accent: Accent {
            base: inv(p.accent.base),
            bg: inv(p.accent.bg),
            light: inv(p.accent.light),
            on: inv(p.accent.on),
            wash: inv(p.accent.wash),
        },
        tones: Tones {
            accent: slots(p.tones.accent),
            positive: slots(p.tones.positive),
            emphasis: slots(p.tones.emphasis),
            danger: slots(p.tones.danger),
        },
        status: Status {
            empty: inv(p.status.empty),
            bad: inv(p.status.bad),
            partial: inv(p.status.partial),
            good: inv(p.status.good),
            on_partial: inv(p.status.on_partial),
        },
        emphasis: inv(p.emphasis),
        warm_fill: inv(p.warm_fill),
        black_text: inv(p.black_text),
        drop_tint: inv(p.drop_tint),
    }
}

/// Every shape the gallery page paints under `theme`: the bounding rectangle and whether it is text.
fn gallery_rects(theme: Theme, page: Page, language: GalleryLanguage) -> Vec<egui::Rect> {
    let ctx = egui::Context::default();
    apply_theme(&ctx, theme);
    ctx.all_styles_mut(|style| style.animation_time = 0.0);
    let mut gallery = Gallery::new(language);
    gallery.page = page;
    let output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
            ..Default::default()
        },
        |ui| gallery.show(ui),
    );
    let rects = output
        .shapes
        .iter()
        .map(|clipped| clipped.shape.visual_bounding_rect())
        .filter(|rect| rect.is_finite())
        .collect();
    output.drop_without_applying_deltas();
    rects
}

/// The Still rule under any palette: a second theme changes colours and nothing else.
#[test]
fn every_gallery_page_has_the_same_rectangles_under_another_theme() {
    assert_ne!(inverted(), Theme::patmos());
    for language in [GalleryLanguage::PtBr, GalleryLanguage::En] {
        for page in Page::ALL {
            let patmos = gallery_rects(Theme::patmos(), page, language);
            let light = gallery_rects(inverted(), page, language);
            assert!(patmos.len() > 20, "{page:?} painted almost nothing");
            assert_eq!(patmos, light, "{page:?} {language:?}");
        }
    }
}

/// The second theme reaches the widgets: a neutral button is painted in its colours.
#[test]
fn widgets_read_the_installed_theme() {
    let ctx = egui::Context::default();
    apply_theme(&ctx, inverted());
    assert_eq!(Theme::of(&ctx), inverted());
    assert_eq!(ctx.global_style().visuals.panel_fill, inverted().surface.bg);
    let fresh = egui::Context::default();
    assert_eq!(Theme::of(&fresh), Theme::patmos());
}

fn collect_rust(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).expect("read dir");
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_rust(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn swatches_rectangle_is_independent_of_the_choice_and_a_click_picks() {
    let colors = [
        color_from_rgba([5, 8, 26, 255]),
        color_from_rgba([59, 108, 255, 255]),
        color_from_rgba([138, 77, 255, 255]),
    ];
    let row = |chosen, enabled| Swatches {
        colors: &colors,
        chosen,
        names: &["a", "b", "c"],
        other_label: "Outra…",
        enabled,
    };
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| {
            let chosen = if case.on { Some(2) } else { None };
            swatches(ui, metrics, "swatches", row(chosen, case.enabled)).rect
        });
        assert_close(got.width(), metrics.px(Swatches::width(3)));
        assert_close(got.height(), metrics.px(SWATCH));
        let second = |response: &Response<SwatchIntent>| {
            let side = metrics.px(SWATCH) + metrics.space(space::MD);
            Pos2::new(response.rect.left() + side * 1.5, response.rect.center().y)
        };
        let picked = poke(
            |ui| swatches(ui, metrics, "swatches", row(Some(0), true)),
            second,
        );
        assert_eq!(picked.intent, Some(SwatchIntent::Pick(1)));
        let other = poke(
            |ui| swatches(ui, metrics, "swatches", row(Some(0), true)),
            |response| Pos2::new(response.rect.right() - 4.0, response.rect.center().y),
        );
        assert_eq!(other.intent, Some(SwatchIntent::Other));
        let off = poke(
            |ui| swatches(ui, metrics, "swatches", row(Some(0), false)),
            second,
        );
        assert_eq!(off.intent, None);
    }
}

#[test]
fn kinds_keep_every_word_in_its_place_and_answer_a_click() {
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let drawn = |selected, empty: &[bool], clicked: Option<usize>| {
            let ctx = egui::Context::default();
            let mut out = None;
            let mut at = Pos2::ZERO;
            for frame in 0..3 {
                let events = match (frame, clicked) {
                    (1, Some(_)) => vec![
                        egui::Event::PointerMoved(at),
                        egui::Event::PointerButton {
                            pos: at,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    (2, Some(_)) => vec![egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                    _ => Vec::new(),
                };
                let input = egui::RawInput {
                    events,
                    ..Default::default()
                };
                let mut full = ctx.run_ui(input, |ui| {
                    let (response, places) = kinds(
                        ui,
                        metrics,
                        "kinds",
                        Kinds {
                            labels: &["Tudo", "Letras", "Fundos animados"],
                            selected,
                            empty,
                            width: 600.0,
                        },
                    );
                    if let Some(word) = clicked {
                        at = places[word].center();
                    }
                    out = Some((response, places));
                });
                full.textures_delta.clear();
            }
            out.expect("drawn")
        };
        let (first, places) = drawn(0, &[], None);
        let (_, other) = drawn(2, &[false, true, false], None);
        assert_eq!(places, other);
        assert_close(first.rect.height(), metrics.px(size::CONTROL));
        assert!(places[2].width() > places[0].width());
        assert_eq!(
            drawn(0, &[false, true, false], Some(1)).0.intent,
            Some(KindsIntent::Choose(1))
        );
    }
}

#[test]
fn segmented_rectangle_is_independent_of_state() {
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| {
            let owned = labels(case);
            segmented(
                ui,
                metrics,
                "segments",
                Segmented {
                    labels: &owned,
                    selected: if case.on { 1 } else { 0 },
                    enabled: case.enabled,
                    width: 360.0,
                },
            )
        });
        assert_close(got.rect.width(), metrics.px(360.0));
        assert_close(got.rect.height(), metrics.px(size::CONTROL));
        let aim = |response: &Response<SegmentIntent>| {
            Pos2::new(response.rect.right() - 4.0, response.rect.center().y)
        };
        assert!(
            poke(
                |ui| {
                    let owned = labels(&DISABLED);
                    segmented(
                        ui,
                        metrics,
                        "segments",
                        Segmented {
                            labels: &owned,
                            selected: 0,
                            enabled: false,
                            width: 360.0,
                        },
                    )
                },
                aim,
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| {
                    let owned = labels(&IDLE);
                    segmented(
                        ui,
                        metrics,
                        "segments",
                        Segmented {
                            labels: &owned,
                            selected: 0,
                            enabled: true,
                            width: 360.0,
                        },
                    )
                },
                aim,
            )
            .intent,
            Some(SegmentIntent::Select(2))
        );
    }
}

#[test]
fn notice_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> Notice<'_> {
        Notice {
            text: case.label,
            close_label: "Close",
            enabled: case.enabled,
            tone: if case.on {
                NoticeTone::Warning
            } else {
                NoticeTone::Info
            },
            action: None,
            count: None,
        }
    }
    let mut widths = Vec::new();
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| notice(ui, metrics, "notice", data(case)));
        assert_close(got.rect.height(), metrics.px(size::NOTICE_CARD));
        widths.push(got.rect.width());
        assert!(
            poke(
                |ui| notice(ui, metrics, "notice", data(&DISABLED)),
                |response| response.close.center(),
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| notice(ui, metrics, "notice", data(&IDLE)),
                |response| response.close.center(),
            )
            .intent,
            Some(NoticeIntent::Close)
        );
    }
    assert_close(widths[0], widths[1]);
}

#[test]
fn slider_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> Slider<'_> {
        Slider {
            label: "Level",
            value: if case.on { 0.66 } else { 0.0 },
            enabled: case.enabled,
            width: 180.0,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| slider(ui, metrics, "slider", data(case)));
        assert_close(got.rect.width(), metrics.px(180.0));
        assert_close(got.rect.height(), metrics.px(size::CONTROL));
        assert!(
            poke(
                |ui| slider(ui, metrics, "slider", data(&DISABLED)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert!(matches!(
            poke(
                |ui| slider(ui, metrics, "slider", data(&IDLE)),
                |response| response.rect.center(),
            )
            .intent,
            Some(SliderIntent::Set(_))
        ));
    }
}

fn position_sample(first: usize, visible: usize, enabled: bool) -> PositionBar<'static> {
    PositionBar {
        label: "Position",
        total: 10,
        visible,
        first,
        height: 200.0,
        enabled,
    }
}

#[test]
fn position_bar_rectangle_is_independent_of_state() {
    let states = [
        ("start", position_sample(0, 3, true)),
        ("middle", position_sample(3, 3, true)),
        ("end", position_sample(7, 3, true)),
        ("all visible", position_sample(0, 10, true)),
        ("disabled", position_sample(3, 3, false)),
    ];
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let mut first = None;
        for (name, bar) in states {
            let got = show(|ui| position_bar(ui, metrics, "bar", bar));
            assert_close(got.rect.width(), metrics.px(super::BAR_W));
            assert_close(got.rect.height(), metrics.px(200.0));
            match first {
                None => first = Some(got.rect),
                Some(expected) => assert_eq!(got.rect, expected, "state {name}"),
            }
        }
        assert!(
            poke(
                |ui| position_bar(ui, metrics, "bar", position_sample(3, 3, false)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert!(
            poke(
                |ui| position_bar(ui, metrics, "bar", position_sample(0, 10, true)),
                |response| response.rect.center(),
            )
            .intent
            .is_none(),
            "all visible is drawn disabled"
        );
    }
}

#[test]
fn dragging_the_position_bar_end_to_end_reaches_the_first_and_the_last_step() {
    let metrics = Metrics::new(1.0);
    let ctx = egui::Context::default();
    styled(&ctx);
    let mut paint =
        |ui: &mut egui::Ui| position_bar(ui, metrics, "bar", position_sample(3, 3, true));
    let laid = run_mut(&ctx, Vec::new(), &mut paint);
    let x = laid.rect.center().x;
    let top = Pos2::new(x, laid.rect.top() + 1.0);
    let bottom = Pos2::new(x, laid.rect.bottom() - 1.0);
    let press = |pos: Pos2, pressed: bool| {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    };
    run_mut(&ctx, press(top, true), &mut paint);
    // A drag starts only after the pointer moves while the button is held.
    let hold = Pos2::new(x, top.y + 8.0);
    run_mut(&ctx, vec![egui::Event::PointerMoved(hold)], &mut paint);
    let at_start = run_mut(&ctx, vec![egui::Event::PointerMoved(top)], &mut paint);
    assert_eq!(at_start.intent, Some(PositionBarIntent::Set(0)));
    let aside = Pos2::new(laid.rect.right() + 300.0, top.y);
    let sideways = run_mut(&ctx, vec![egui::Event::PointerMoved(aside)], &mut paint);
    assert_eq!(sideways.intent, Some(PositionBarIntent::Set(0)));
    let at_end = run_mut(&ctx, vec![egui::Event::PointerMoved(bottom)], &mut paint);
    assert_eq!(at_end.intent, Some(PositionBarIntent::Set(7)));
    run_mut(&ctx, press(bottom, false), &mut paint);
}

#[test]
fn clicking_the_position_bar_track_asks_for_a_step() {
    let metrics = Metrics::new(1.0);
    let got = poke(
        |ui| position_bar(ui, metrics, "bar", position_sample(0, 3, true)),
        |response| Pos2::new(response.rect.center().x, response.rect.bottom() - 1.0),
    );
    assert_eq!(got.intent, Some(PositionBarIntent::Set(7)));
}

#[test]
fn arrow_keys_move_a_focused_position_bar() {
    let metrics = Metrics::new(1.0);
    let ctx = egui::Context::default();
    styled(&ctx);
    let mut paint =
        |ui: &mut egui::Ui| position_bar(ui, metrics, "bar", position_sample(3, 3, true));
    run_mut(&ctx, Vec::new(), &mut paint);
    run_mut(
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        &mut paint,
    );
    let moved = run_mut(
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        &mut paint,
    );
    assert_eq!(moved.intent, Some(PositionBarIntent::Set(4)));
}

#[test]
fn switch_rectangle_is_independent_of_state() {
    fn data(case: &Case) -> Switch<'_> {
        Switch {
            label: case.label,
            on: case.on,
            enabled: case.enabled,
            width: 180.0,
        }
    }
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| switch(ui, metrics, "switch", data(case)));
        assert_close(got.rect.width(), metrics.px(180.0));
        assert_close(got.rect.height(), metrics.px(size::CONTROL));
        assert!(
            poke(
                |ui| switch(ui, metrics, "switch", data(&DISABLED)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
        assert_eq!(
            poke(
                |ui| switch(ui, metrics, "switch", data(&IDLE)),
                |response| response.rect.center(),
            )
            .intent,
            Some(SwitchIntent::Toggle)
        );
    }
}

#[test]
fn choice_grid_lays_out_equal_joined_cells_and_reports_the_click() {
    let labels = ["A", "B", "C", "D", "E"];
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let control = metrics.px(size::CONTROL);
        let grid = |selected, columns, enabled| ChoiceGrid {
            labels: &labels,
            selected,
            columns,
            enabled,
            item_enabled: &[],
            width: 220.0,
        };
        let (laid, shapes) =
            show_shapes(|ui| choice_grid(ui, metrics, "grid", grid(Some(2), 2, true)));
        assert_close(laid.rect.width(), metrics.px(220.0));
        assert_close(laid.rect.height(), control * 3.0);
        // Cells share the width with no gap: one joined well.
        let cell_w = laid.rect.width() / 2.0;
        let cell = |index: usize| {
            egui::Rect::from_min_size(
                laid.rect.min
                    + egui::vec2((index % 2) as f32 * cell_w, (index / 2) as f32 * control),
                egui::vec2(cell_w, control),
            )
        };
        let well = body_colors(&shapes, laid.rect);
        assert_eq!(well.0, Theme::patmos().surface.control);
        let chosen = body_colors(&shapes, cell(2).shrink(metrics.px(2.0)));
        assert_eq!(chosen.0, Theme::patmos().accent.bg);
        assert_eq!(chosen.1, Theme::patmos().accent.base);
        for index in 0..labels.len() {
            assert_eq!(
                poke(
                    |ui| choice_grid(ui, metrics, "grid", grid(Some(2), 2, true)),
                    |_| cell(index).center(),
                )
                .intent,
                Some(ChoiceIntent::Choose(index))
            );
        }
        assert!(
            poke(
                |ui| choice_grid(ui, metrics, "grid", grid(None, 2, false)),
                |_| cell(3).center(),
            )
            .intent
            .is_none()
        );
        let (none, _) = show_shapes(|ui| choice_grid(ui, metrics, "grid", grid(None, 2, true)));
        assert_eq!(none.rect, laid.rect, "the choice never moves the grid");

        let wide = ChoiceGrid {
            labels: &["Um", "Dois"],
            selected: None,
            columns: 4,
            enabled: true,
            item_enabled: &[],
            width: 200.0,
        };
        let quarter = metrics.px(200.0) / 4.0;
        let picked = poke(
            |ui| choice_grid(ui, metrics, "wide", wide),
            |shown| shown.rect.left_center() + egui::vec2(quarter * 1.5, 0.0),
        );
        assert_eq!(picked.intent, Some(ChoiceIntent::Choose(1)));
        assert_close(picked.rect.height(), control);

        let stacked = ChoiceGrid {
            labels: &["Um", "Dois"],
            selected: None,
            columns: 0,
            enabled: true,
            item_enabled: &[],
            width: 80.0,
        };
        let (stack, _) = show_shapes(|ui| choice_grid(ui, metrics, "stack", stacked));
        assert_close(stack.rect.height(), control * 2.0);
    }
}

#[test]
fn a_disabled_choice_keeps_its_cell_and_ignores_the_click() {
    let labels = ["A", "B", "C"];
    let metrics = Metrics::new(1.0);
    let control = metrics.px(size::CONTROL);
    let open = ChoiceGrid {
        labels: &labels,
        selected: Some(0),
        columns: 3,
        enabled: true,
        item_enabled: &[],
        width: 240.0,
    };
    let dimmed = ChoiceGrid {
        item_enabled: &[true, true, false],
        ..open
    };
    let (laid, _) = show_shapes(|ui| choice_grid(ui, metrics, "grid", open));
    let (same, _) = show_shapes(|ui| choice_grid(ui, metrics, "grid", dimmed));
    assert_eq!(same.rect, laid.rect, "a dimmed cell keeps the grid");
    let cell_w = laid.rect.width() / 3.0;
    let cell = |index: usize| {
        egui::Rect::from_min_size(
            laid.rect.min + egui::vec2(index as f32 * cell_w, 0.0),
            egui::vec2(cell_w, control),
        )
    };
    assert!(
        poke(
            |ui| choice_grid(ui, metrics, "grid", dimmed),
            |_| cell(2).center(),
        )
        .intent
        .is_none(),
        "a dimmed cell is not clickable"
    );
    assert_eq!(
        poke(
            |ui| choice_grid(ui, metrics, "grid", dimmed),
            |_| cell(1).center(),
        )
        .intent,
        Some(ChoiceIntent::Choose(1))
    );
}

/// Tab to the control, then check that it reports its label and draws the 2 px focus ring.
fn assert_focus_ring_and_label(
    name: &str,
    label: &str,
    mut paint: impl FnMut(&mut egui::Ui) -> egui::Rect,
) {
    let ctx = egui::Context::default();
    styled(&ctx);
    let tab = || {
        vec![egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]
    };
    let mut reported = Vec::new();
    let mut rect = egui::Rect::NOTHING;
    let mut ring = false;
    for frame in 0..4 {
        let events = if frame == 1 { tab() } else { Vec::new() };
        let mut found = egui::Rect::NOTHING;
        let output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
                events,
                ..Default::default()
            },
            |ui| found = paint(ui),
        );
        rect = found;
        for event in &output.platform_output.events {
            if let egui::output::OutputEvent::FocusGained(info) = event {
                reported.push(info.label.clone());
            }
        }
        ring = output.shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => {
                (shape.stroke.width - super::size::FOCUS_RING).abs() < 0.01
                    && shape.stroke.color == Theme::patmos().border.focus
                    && shape.rect.contains_rect(rect.shrink(1.0))
                    || (shape.stroke.width - super::size::FOCUS_RING).abs() < 0.01
                        && shape.stroke.color == Theme::patmos().border.focus
                        && rect.contains_rect(shape.rect.shrink(0.5))
            }
            _ => false,
        });
        output.drop_without_applying_deltas();
    }
    assert!(!rect.is_negative(), "{name} has a rectangle");
    assert_eq!(reported, vec![Some(label.to_owned())], "{name} label");
    assert!(ring, "{name} draws a focus ring");
}

#[test]
fn every_control_draws_a_focus_ring_and_reports_its_label() {
    let m = Metrics::new(1.0);
    assert_focus_ring_and_label("button", "Go", |ui| {
        super::Button::new("Go")
            .width(super::Width::Fixed(112.0))
            .show(ui, m, "b")
            .rect
    });
    assert_focus_ring_and_label("icon button", "Tip", |ui| {
        super::IconButton::new(super::Icon::Check, "Tip")
            .show(ui, m, "ib")
            .rect
    });
    assert_focus_ring_and_label("menu root", "Root", |ui| {
        super::menu_root(
            ui,
            m,
            "mr",
            super::MenuRoot {
                label: "Root",
                open: false,
                on: false,
                caret: true,
                width: 80.0,
                height: 32.0,
                radius: 6,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("menu item", "Item", |ui| {
        super::menu_item(
            ui,
            m,
            "mi",
            super::MenuItem {
                label: "Item",
                key: None,
                value: None,
                check: None,
                enabled: true,
                width: 160.0,
                separator: false,
                danger: false,
                caret: false,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("shortcut", "F1 Help", |ui| {
        super::shortcut_button(
            ui,
            m,
            "sc",
            super::ShortcutButton {
                key: "F1",
                label: "Help",
                on: false,
                enabled: true,
                warm: false,
                width: 80.0,
                strong: false,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("choice grid", "One", |ui| {
        choice_grid(
            ui,
            m,
            "cg",
            ChoiceGrid {
                labels: &["One", "Two"],
                selected: None,
                columns: 2,
                enabled: true,
                item_enabled: &[],
                width: 200.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("segmented", "A", |ui| {
        segmented(
            ui,
            m,
            "sg",
            Segmented {
                labels: &["A", "B"],
                selected: 1,
                enabled: true,
                width: 200.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("switch", "Mute", |ui| {
        switch(
            ui,
            m,
            "sw",
            Switch {
                label: "Mute",
                on: false,
                enabled: true,
                width: 160.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("slider", "Level", |ui| {
        slider(
            ui,
            m,
            "sl",
            Slider {
                label: "Level",
                value: 0.5,
                enabled: true,
                width: 180.0,
            },
        )
        .rect
    });
    assert_focus_ring_and_label("position bar", "Position", |ui| {
        position_bar(ui, m, "pb", position_sample(3, 3, true)).rect
    });
    assert_focus_ring_and_label("notice close", "Close", |ui| {
        notice(
            ui,
            m,
            "n",
            Notice {
                text: "Hello",
                close_label: "Close",
                enabled: true,
                tone: NoticeTone::Info,
                action: None,
                count: None,
            },
        )
        .close
    });
}

#[test]
fn space_presses_a_focused_control() {
    let ctx = egui::Context::default();
    styled(&ctx);
    let key = |key, pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let mut paint = |ui: &mut egui::Ui| {
        super::Button::new("Go")
            .width(super::Width::Fixed(112.0))
            .show(ui, Metrics::new(1.0), "c")
    };
    run_mut(&ctx, Vec::new(), &mut paint);
    run_mut(&ctx, vec![key(egui::Key::Tab, true)], &mut paint);
    run_mut(&ctx, Vec::new(), &mut paint);
    let mut fired = false;
    for events in [
        vec![key(egui::Key::Space, true)],
        vec![key(egui::Key::Space, false)],
    ] {
        fired |= run_mut(&ctx, events, &mut paint).intent == Some(super::ButtonIntent::Press);
    }
    assert!(fired, "Space presses the focused button");
}

#[test]
fn button_rectangle_is_independent_of_variant_and_state() {
    use super::{Button, Icon, IconButton, Size, Tone, Variant, Width};
    // Every variant, the tones that recolour the default one, every size, every state.
    let looks: Vec<(Variant, Option<Tone>)> = Variant::ALL
        .into_iter()
        .map(|v| (v, None))
        .chain([Tone::Positive, Tone::Emphasis].map(|t| (Variant::Default, Some(t))))
        .collect();
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        for size in [Size::Sm, Size::Md, Size::Lg] {
            for &(variant, tone) in &looks {
                let got = stable(|ui, case| {
                    let mut button = Button::new(case.label)
                        .variant(variant)
                        .size(size)
                        .width(Width::Fixed(112.0))
                        .icon(Icon::Check)
                        .key("B")
                        .on(case.on)
                        .enabled(case.enabled);
                    if let Some(tone) = tone {
                        button = button.tone(tone);
                    }
                    button.show(ui, metrics, "button").rect
                });
                assert_close(got.width(), metrics.px(112.0));
                assert_close(got.height(), metrics.px(size.height()));
                let icon = stable(|ui, case| {
                    IconButton::new(Icon::Trash, "Apagar")
                        .variant(variant)
                        .size(size)
                        .on(case.on)
                        .warm(case.on)
                        .enabled(case.enabled)
                        .show(ui, metrics, "icon")
                        .rect
                });
                assert_close(icon.width(), metrics.px(size.height()));
                assert_close(icon.height(), metrics.px(size.height()));
            }
        }
        // Variant alone never moves a fitted button either.
        let fit = |variant| {
            show(|ui| {
                Button::new("Ok")
                    .variant(variant)
                    .show(ui, metrics, "button")
                    .rect
            })
        };
        for variant in Variant::ALL {
            assert_eq!(fit(Variant::Secondary), fit(variant), "{variant:?}");
        }
    }
}

#[test]
fn a_key_before_the_label_and_a_warm_light_take_the_same_room_as_a_key_after_it() {
    use super::{Button, Size, Variant};
    let metrics = Metrics::new(1.0);
    for size in [Size::Sm, Size::Md] {
        let after = stable(|ui, case| {
            Button::new("Refrão")
                .variant(Variant::Ghost)
                .size(size)
                .key("2")
                .on(case.on)
                .show(ui, metrics, "button")
                .rect
        });
        let before = stable(|ui, case| {
            Button::new("Refrão")
                .variant(Variant::Ghost)
                .size(size)
                .key_first("2")
                .on(case.on)
                .warm(case.on)
                .show(ui, metrics, "button")
                .rect
        });
        assert_eq!(before, after);
    }
}

#[test]
fn button_clicks_only_when_enabled() {
    use super::buttons::ButtonIntent;
    use super::{Button, Icon, IconButton, Variant};
    let metrics = Metrics::new(1.0);
    let at = |response: &Response<ButtonIntent>| response.rect.center();
    let fired = poke(|ui| Button::new("Ok").show(ui, metrics, "b"), at);
    assert_eq!(fired.intent, Some(ButtonIntent::Press));
    let silent = poke(
        |ui| Button::new("Ok").enabled(false).show(ui, metrics, "b"),
        at,
    );
    assert!(silent.intent.is_none());
    let icon = poke(
        |ui| {
            IconButton::new(Icon::Trash, "Apagar")
                .variant(Variant::Destructive)
                .show(ui, metrics, "i")
        },
        at,
    );
    assert_eq!(icon.intent, Some(ButtonIntent::Press));
    assert_close(icon.rect.width(), icon.rect.height());
}

/// Only the destructive variant is red.
#[test]
fn only_destructive_is_red() {
    use super::Variant;
    let red = |variant| super::buttons_face(variant).fill;
    for variant in Variant::ALL {
        assert_eq!(
            red(variant) == Theme::patmos().tones.danger.fill,
            variant == Variant::Destructive,
            "{variant:?}"
        );
    }
}

/// Outline and ghost are transparent at rest; the secondary variant is filled.
#[test]
fn quiet_variants_are_transparent_at_rest() {
    use super::Variant;
    for variant in [Variant::Outline, Variant::Ghost] {
        assert_eq!(super::buttons_face(variant).fill.a(), 0, "{variant:?}");
    }
    assert_eq!(super::buttons_face(Variant::Ghost).border.a(), 0);
    assert_eq!(
        super::buttons_face(Variant::Outline).border,
        Theme::patmos().border.control
    );
    assert_eq!(
        super::buttons_face(Variant::Secondary).fill,
        Theme::patmos().surface.control
    );
}

mod modal_tests {
    use egui::{self, Pos2, Rect};

    use super::super::modal::ConfirmResponse;
    use super::super::modal::{Confirm, Prompt, confirm, prompt};
    use super::super::{ConfirmIntent, DIALOG_H, DIALOG_W};
    use super::{BUTTON_W, LONG, Metrics, assert_close, pointer_click, run_mut, styled};

    fn key(key: egui::Key) -> Vec<egui::Event> {
        [true, false]
            .map(|pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            })
            .to_vec()
    }

    /// Opens the dialog, lets it settle for three frames, then plays `events` and returns the
    /// settled response and everything the event frames answered.
    fn play(
        mut paint: impl FnMut(&mut egui::Ui) -> ConfirmResponse,
        events: impl Fn(&ConfirmResponse) -> Vec<Vec<egui::Event>>,
    ) -> (ConfirmResponse, Vec<ConfirmResponse>) {
        let ctx = egui::Context::default();
        styled(&ctx);
        let mut settled = run_mut(&ctx, Vec::new(), &mut paint);
        for _ in 0..3 {
            settled = run_mut(&ctx, Vec::new(), &mut paint);
        }
        let answers = events(&settled)
            .into_iter()
            .map(|frame| run_mut(&ctx, frame, &mut paint))
            .collect();
        (settled, answers)
    }

    fn ask(ui: &mut egui::Ui, title: &str, body: &str, danger: bool) -> ConfirmResponse {
        confirm(
            &ui.ctx().clone(),
            Metrics::new(1.0),
            "q",
            Confirm {
                title,
                body,
                confirm_label: "Yes",
                cancel_label: "No",
                danger,
            },
        )
    }

    fn intents(answers: &[ConfirmResponse]) -> Vec<ConfirmIntent> {
        answers.iter().filter_map(|answer| answer.intent).collect()
    }

    #[test]
    fn dialog_rectangles_are_stable_across_title_and_body_length() {
        for scale in [1.0, 0.75] {
            let metrics = Metrics::new(scale);
            let mut seen: Vec<ConfirmResponse> = Vec::new();
            for (title, body) in [("Ok", "Ok"), (LONG, LONG), ("Ok", &LONG.repeat(8))] {
                let (settled, _) = play(
                    |ui| {
                        confirm(
                            &ui.ctx().clone(),
                            metrics,
                            "q",
                            Confirm {
                                title,
                                body,
                                confirm_label: "Yes",
                                cancel_label: "No",
                                danger: true,
                            },
                        )
                    },
                    |_| Vec::new(),
                );
                seen.push(settled);
            }
            let first = seen[0];
            assert!(seen.iter().all(|shown| *shown == first), "{seen:?}");
            assert_close(first.rect.width(), metrics.px(DIALOG_W));
            assert_close(first.rect.height(), metrics.px(DIALOG_H));
            assert_close(first.confirm.width(), metrics.px(BUTTON_W));
            assert_close(first.cancel.width(), metrics.px(BUTTON_W));
            assert_close(first.cancel.top(), first.confirm.top());
            assert!(first.cancel.right() < first.confirm.left());
            assert!(
                Rect::from_min_max(first.rect.min, first.rect.max).contains_rect(first.confirm)
            );
        }
    }

    #[test]
    fn esc_cancels() {
        for danger in [false, true] {
            let (_, answers) = play(
                |ui| ask(ui, "T", "B", danger),
                |_| vec![key(egui::Key::Escape)],
            );
            assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
        }
    }

    #[test]
    fn a_click_on_the_backdrop_cancels_even_a_danger_dialog() {
        for danger in [false, true] {
            let (_, answers) = play(
                |ui| ask(ui, "T", "B", danger),
                |_| vec![pointer_click(Pos2::new(2.0, 2.0))],
            );
            assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
        }
    }

    #[test]
    fn an_alert_has_one_button_and_scrolls_a_long_body() {
        let paint = |ui: &mut egui::Ui| {
            super::super::alert(
                &ui.ctx().clone(),
                Metrics::new(1.0),
                "a",
                super::super::Alert {
                    title: "T",
                    body: &LONG.repeat(60),
                    close_label: "Close",
                },
            )
        };
        let (settled, answers) = play(paint, |settled| {
            vec![pointer_click(settled.confirm.center())]
        });
        assert_close(settled.rect.height(), DIALOG_H);
        assert_eq!(intents(&answers), vec![ConfirmIntent::Confirm]);
        let (_, answers) = play(paint, |_| vec![key(egui::Key::Escape)]);
        assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
    }

    #[test]
    fn enter_confirms_and_a_danger_dialog_starts_on_the_safe_button() {
        let (_, answers) = play(
            |ui| ask(ui, "T", "B", false),
            |_| vec![key(egui::Key::Enter)],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Confirm]);
        let (_, answers) = play(
            |ui| ask(ui, "T", "B", true),
            |_| vec![key(egui::Key::Enter)],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
    }

    #[test]
    fn a_third_button_answers_only_a_click_and_leaves_the_others_apart() {
        let paint = |ui: &mut egui::Ui| {
            super::super::choose(
                &ui.ctx().clone(),
                Metrics::new(1.0),
                "c",
                super::super::Choice {
                    title: "T",
                    body: "B",
                    confirm_label: "One",
                    cancel_label: "Cancel",
                    aside_label: "Both",
                },
            )
        };
        let asides = |answers: &[ConfirmResponse]| {
            let clicked = |answer: &&ConfirmResponse| answer.aside.is_some_and(|(_, on)| on);
            answers.iter().filter(clicked).count()
        };
        let (settled, answers) = play(paint, |settled| {
            vec![pointer_click(
                settled.aside.expect("a third button").0.center(),
            )]
        });
        let (aside, _) = settled.aside.expect("a third button");
        assert!(settled.rect.contains_rect(aside));
        assert!(aside.right() < settled.cancel.left());
        assert!(settled.cancel.right() < settled.confirm.left());
        assert_eq!((asides(&answers), intents(&answers)), (1, vec![]));
        for event in [
            key(egui::Key::Enter),
            key(egui::Key::Escape),
            pointer_click(Pos2::new(2.0, 2.0)),
        ] {
            let (_, answers) = play(paint, |_| vec![event.clone()]);
            assert_eq!(asides(&answers), 0, "{event:?}");
            assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel], "{event:?}");
        }
    }

    #[test]
    fn buttons_answer_a_click() {
        let (_, answers) = play(
            |ui| ask(ui, "T", "B", true),
            |settled| vec![pointer_click(settled.confirm.center())],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Confirm]);
        let (_, answers) = play(
            |ui| ask(ui, "T", "B", false),
            |settled| vec![pointer_click(settled.cancel.center())],
        );
        assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
    }

    #[test]
    fn prompt_confirm_waits_for_a_valid_text() {
        let run_prompt =
            |error: Option<&'static str>, events: fn(&ConfirmResponse) -> Vec<Vec<egui::Event>>| {
                let mut text = String::from("name");
                play(
                    |ui| {
                        prompt(
                            &ui.ctx().clone(),
                            Metrics::new(1.0),
                            "p",
                            &mut text,
                            Prompt {
                                title: "T",
                                label: "Name",
                                hint: "",
                                confirm_label: "Ok",
                                cancel_label: "No",
                                error,
                            },
                        )
                    },
                    events,
                )
            };
        let click = |settled: &ConfirmResponse| vec![pointer_click(settled.confirm.center())];
        let (_, answers) = run_prompt(None, click);
        assert_eq!(intents(&answers), vec![ConfirmIntent::Confirm]);
        let (_, answers) = run_prompt(Some("Taken"), click);
        assert!(intents(&answers).is_empty());
        let (_, answers) = run_prompt(Some("Taken"), |_| vec![key(egui::Key::Enter)]);
        assert!(intents(&answers).is_empty());
        let (_, answers) = run_prompt(Some("Taken"), |_| vec![key(egui::Key::Escape)]);
        assert_eq!(intents(&answers), vec![ConfirmIntent::Cancel]);
        let _ = Pos2::ZERO;
    }
}

#[test]
fn select_rectangle_is_independent_of_option_and_state() {
    use super::{Select, Width, select};
    let options: Vec<String> = ["Curto", LONG, "Outro"].map(String::from).into();
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let got = stable(|ui, case| {
            let shown = if case.on { LONG } else { "Curto" };
            select(
                ui,
                metrics,
                "select",
                Select::new(shown, &options)
                    .selected(case.on.then_some(1))
                    .enabled(case.enabled)
                    .width(Width::Fixed(200.0)),
            )
            .rect
        });
        assert_close(got.width(), metrics.px(200.0));
        assert_close(got.height(), metrics.px(super::size::CONTROL));
    }
}

#[test]
fn menu_item_rectangle_is_independent_of_key_check_and_state() {
    use super::{MenuItem, menu_item};
    let metrics = Metrics::new(1.0);
    let got = stable(|ui, case| {
        menu_item(
            ui,
            metrics,
            "item",
            MenuItem {
                label: case.label,
                key: case.on.then_some("Ctrl+Shift+N"),
                value: (case.on || case.name == "long").then_some(LONG),
                check: case.on.then_some(true),
                enabled: case.enabled,
                width: 160.0,
                separator: false,
                danger: false,
                caret: case.on || case.name == "long",
            },
        )
        .rect
    });
    assert_close(got.width(), 160.0);
    assert_close(got.height(), super::button::MENU_ITEM_H);
}

#[test]
fn field_rectangle_is_the_same_with_no_help_help_or_error() {
    use super::field::{Field, TextInput, edit_in};
    for scale in [1.0, 0.75] {
        for inline in [false, true] {
            let metrics = Metrics::new(scale);
            let rects: Vec<_> = [
                (None, None),
                (Some("Ajuda"), None),
                (Some("Ajuda"), Some("Erro")),
                (None, Some("Erro")),
            ]
            .into_iter()
            .map(|(help, error)| {
                show(|ui| {
                    let mut text = String::from("x");
                    let shown = Field {
                        label: "Nome",
                        help,
                        error,
                        inline,
                        no_help: false,
                    }
                    .show(
                        ui,
                        metrics,
                        "f",
                        300.0,
                        size::CONTROL,
                        |ui, control, invalid| {
                            edit_in(
                                ui,
                                metrics,
                                control,
                                TextInput {
                                    text: &mut text,
                                    hint: "",
                                    enabled: true,
                                    on: false,
                                    width: 0.0,
                                    password: false,
                                    number: false,
                                    focus: false,
                                    select_all: false,
                                    invalid,
                                },
                            )
                            .rect
                        },
                    );
                    (shown.rect, shown.control, shown.inner)
                })
            })
            .collect();
            assert!(rects.windows(2).all(|pair| pair[0] == pair[1]), "{rects:?}");
            let height = Field {
                label: "",
                help: None,
                error: None,
                inline,
                no_help: false,
            }
            .height(size::CONTROL);
            assert_close(rects[0].0.height(), metrics.px(height));
        }
    }
}

#[test]
fn text_input_number_refuses_letters_and_disabled_sends_nothing() {
    use super::field::{TextInput, text_input};
    let metrics = Metrics::new(1.0);
    let ctx = egui::Context::default();
    styled(&ctx);
    let mut text = String::new();
    let paint = |ui: &mut egui::Ui, text: &mut String, enabled: bool, number: bool| {
        text_input(
            ui,
            metrics,
            "n",
            TextInput {
                text,
                hint: "",
                enabled,
                on: false,
                width: 200.0,
                password: false,
                number,
                focus: true,
                select_all: false,
                invalid: false,
            },
        )
    };
    run_mut(&ctx, Vec::new(), &mut |ui| paint(ui, &mut text, true, true));
    let typed = |ctx: &egui::Context, text: &mut String, key: &str, enabled: bool| {
        run_mut(ctx, vec![egui::Event::Text(key.into())], &mut |ui| {
            paint(ui, text, enabled, enabled)
        })
    };
    typed(&ctx, &mut text, "a", true);
    typed(&ctx, &mut text, "1", true);
    typed(&ctx, &mut text, "b", true);
    assert_eq!(text, "1");

    let ctx = egui::Context::default();
    styled(&ctx);
    let mut text = String::from("Ok");
    run_mut(&ctx, Vec::new(), &mut |ui| {
        paint(ui, &mut text, false, false)
    });
    let got = typed(&ctx, &mut text, "Z", false);
    assert!(got.intent.is_none());
    assert_eq!(text, "Ok");
}

#[test]
fn sheet_body_and_close_are_independent_of_title_and_state() {
    use super::{Cut, SheetSpec, sheet};
    for scale in [1.0, 0.75] {
        let metrics = Metrics::new(scale);
        let rect = egui::Rect::from_min_size(Pos2::new(20.0, 10.0), egui::vec2(560.0, 400.0));
        let mut seen = Vec::new();
        for case in CASES {
            let got = show(|ui| {
                sheet(
                    ui,
                    metrics,
                    rect,
                    "sheet",
                    SheetSpec {
                        title: case.label,
                        close_label: "Close",
                        fill: Theme::patmos().surface.panel,
                    },
                    |_, _| (),
                )
                .0
            });
            seen.push((got.rect, got.body, got.close));
        }
        assert!(seen.windows(2).all(|pair| pair[0] == pair[1]));
        let (_, body, close) = seen[0];
        assert_close(close.right(), rect.right() - metrics.px(super::space::MD));
        assert_close(close.width(), metrics.px(super::NARROW_W));
        // The header stays TITLE_H. The close button is the small control, so a
        // space step of padding remains above it and below it.
        assert_close(close.height(), metrics.px(size::CONTROL_SM));
        let inset = close.top() - rect.top();
        assert_close(inset, (metrics.px(super::TITLE_H) - close.height()) * 0.5);
        assert!(
            inset + f32::EPSILON >= metrics.px(space::SM),
            "close button inset {inset}"
        );
        assert!(!body.intersects(close));
        assert!(rect.contains_rect(body));
    }
    let mut cut = Cut::new(egui::Rect::from_min_size(
        Pos2::ZERO,
        egui::vec2(100.0, 80.0),
    ));
    let top = cut.top(30.0);
    let right = cut.right(40.0);
    assert_eq!(top.height(), 30.0);
    assert_eq!(right.width(), 40.0);
    assert_eq!(cut.rest().size(), egui::vec2(60.0, 50.0));
    assert_eq!(cut.bottom(500.0).height(), 50.0);
    assert_eq!(cut.rest().height(), 0.0);
}

#[test]
fn notice_with_action_keeps_its_rectangle_and_reports_both_buttons() {
    let metrics = Metrics::new(1.0);
    let data = |action| Notice {
        text: "Hello",
        close_label: "Close",
        enabled: true,
        tone: NoticeTone::Success,
        action,
        count: None,
    };
    let plain = show(|ui| notice(ui, metrics, "n", data(None)));
    let with = show(|ui| notice(ui, metrics, "n", data(Some("Undo"))));
    assert_eq!(plain.rect, with.rect);
    assert_eq!(plain.close, with.close);
    let action = with.action.expect("action rect");
    // The action is across the bottom of the card, under the close button.
    assert!(action.top() > with.close.bottom());
    assert!(with.rect.contains_rect(action));
    assert_eq!(
        poke(
            |ui| notice(ui, metrics, "n", data(Some("Undo"))),
            |response| response.action.expect("action").center(),
        )
        .intent,
        Some(NoticeIntent::Action)
    );
}

/// Ticket 05: slider row and colour picker. Kept in one module so a parallel kit
/// addition can land beside it.
mod slider_row_and_colour_picker {
    use super::{
        LONG, Metrics, Pos2, assert_close, assert_focus_ring_and_label, pointer_click, poke,
        screen, show, size, styled,
    };
    use crate::{
        ColourPicker, ColourPickerIntent, SliderRow, SliderRowIntent, SliderScale, colour_picker,
        slider_row,
    };

    const ROW_W: f32 = 320.0;

    fn row<'a>(label: &'a str, value: f32, text: &'a str, enabled: bool) -> SliderRow<'a> {
        SliderRow {
            label,
            value,
            min: 2.0,
            max: 60.0,
            default: 16.0,
            scale: SliderScale::Logarithmic,
            text,
            widest: "180 °",
            enabled,
            width: ROW_W,
        }
    }

    fn key(key: egui::Key, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn run_at<T>(
        ctx: &egui::Context,
        time: f64,
        events: Vec<egui::Event>,
        paint: &mut impl FnMut(&mut egui::Ui) -> T,
    ) -> T {
        let mut result = None;
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, screen())),
                time: Some(time),
                events,
                predicted_dt: 1.0 / 60.0,
                ..Default::default()
            },
            |ui| {
                result = Some(paint(ui));
            },
        )
        .drop_without_applying_deltas();
        result.expect("the test ui ran")
    }

    fn click_at(pos: Pos2) -> Vec<egui::Event> {
        pointer_click(pos)
    }

    #[test]
    fn slider_row_rectangle_is_independent_of_state() {
        for scale in [1.0, 0.75] {
            let metrics = Metrics::new(scale);
            let rects: Vec<_> = [
                ("Brilho", 2.0, "2 s", true),
                ("Brilho", 16.0, "16 s", true),
                ("Brilho", 60.0, "60 s", true),
                ("Brilho", 16.0, "16 s", false),
                (LONG, 16.0, "16 s", true),
            ]
            .into_iter()
            .map(|(label, value, text, enabled)| {
                show(|ui| slider_row(ui, metrics, "row", row(label, value, text, enabled)).rect)
            })
            .collect();
            for rect in &rects[1..] {
                assert_eq!(*rect, rects[0], "slider row moved with its state");
            }
            assert_close(rects[0].width(), metrics.px(ROW_W));
            assert_close(rects[0].height(), metrics.px(size::CONTROL));
        }
    }

    #[test]
    fn slider_row_track_does_not_move_when_the_value_text_changes() {
        let metrics = Metrics::new(1.0);
        let short = show(|ui| slider_row(ui, metrics, "row", row("Speed", 2.0, "2 s", true)));
        let long = show(|ui| slider_row(ui, metrics, "row", row("Speed", 16.0, "16 s", true)));
        assert_eq!(short.rect, long.rect);
        // A click at the same point of the track must land on the same mapped value.
        let aim = |response: &crate::Response<SliderRowIntent>| {
            Pos2::new(
                response.rect.left() + metrics.px(96.0 + 40.0),
                response.rect.center().y,
            )
        };
        let a = poke(
            |ui| slider_row(ui, metrics, "row", row("Speed", 2.0, "2 s", true)),
            aim,
        );
        let b = poke(
            |ui| slider_row(ui, metrics, "row", row("Speed", 16.0, "16 s", true)),
            aim,
        );
        assert_eq!(a.intent, b.intent);
        assert!(matches!(a.intent, Some(SliderRowIntent::Set(_))));
    }

    #[test]
    fn a_double_click_resets_the_slider_row() {
        let metrics = Metrics::new(1.0);
        let ctx = egui::Context::default();
        styled(&ctx);
        let mut paint =
            |ui: &mut egui::Ui| slider_row(ui, metrics, "row", row("Speed", 40.0, "40 s", true));
        let first = run_at(&ctx, 0.0, Vec::new(), &mut paint);
        let pos = first.rect.center();
        run_at(&ctx, 0.05, click_at(pos), &mut paint);
        let second = run_at(&ctx, 0.15, click_at(pos), &mut paint);
        assert_eq!(second.intent, Some(SliderRowIntent::Set(16.0)));
    }

    #[test]
    fn a_disabled_slider_row_sends_nothing() {
        let metrics = Metrics::new(1.0);
        assert!(
            poke(
                |ui| slider_row(ui, metrics, "row", row("Speed", 16.0, "16 s", false)),
                |response| response.rect.center(),
            )
            .intent
            .is_none()
        );
    }

    #[test]
    fn slider_row_arrows_move_on_the_given_scale() {
        let metrics = Metrics::new(1.0);
        let ctx = egui::Context::default();
        styled(&ctx);
        let mut paint =
            |ui: &mut egui::Ui| slider_row(ui, metrics, "row", row("Speed", 2.0, "2 s", true));
        run_at(&ctx, 0.0, Vec::new(), &mut paint);
        run_at(&ctx, 0.02, vec![key(egui::Key::Tab, true)], &mut paint);
        run_at(&ctx, 0.04, Vec::new(), &mut paint);
        let moved = run_at(
            &ctx,
            0.06,
            vec![key(egui::Key::ArrowRight, true)],
            &mut paint,
        );
        let Some(SliderRowIntent::Set(value)) = moved.intent else {
            panic!(
                "arrow keys move a focused slider row, got {:?}",
                moved.intent
            );
        };
        // Logarithmic 2–60: one twentieth of the track from the minimum is far below the
        // linear step (which would land near 4.9).
        assert!(value > 2.0 && value < 3.0, "log step from 2 s gave {value}");
    }

    #[test]
    fn slider_row_draws_a_focus_ring_and_reports_its_label() {
        let m = Metrics::new(1.0);
        assert_focus_ring_and_label("slider row", "Speed", |ui| {
            slider_row(ui, m, "row", row("Speed", 16.0, "16 s", true)).rect
        });
    }

    fn picker_labels() -> (&'static str, &'static str, &'static str, &'static str) {
        ("Light colour", "Shade", "Hue", "Hex")
    }

    fn draw_picker(
        ui: &mut egui::Ui,
        metrics: Metrics,
        colour: [u8; 3],
        hex: &mut String,
        enabled: bool,
        error: Option<&str>,
    ) -> crate::Response<ColourPickerIntent> {
        let (title, shade, hue, hex_label) = picker_labels();
        colour_picker(
            ui,
            metrics,
            "picker",
            ColourPicker {
                title,
                colour,
                hex,
                hex_label,
                hex_hint: "#8a4dff",
                error: error.unwrap_or("Not a colour"),
                shade_label: shade,
                hue_label: hue,
                enabled,
            },
        )
    }

    #[test]
    fn colour_picker_rectangle_is_independent_of_state() {
        for scale in [1.0, 0.75] {
            let metrics = Metrics::new(scale);
            let mut hex_ok = String::from("#d48c64");
            let mut hex_bad = String::from("nope");
            let mut hex_grey = String::from("#808080");
            let mut hex_off = String::from("#d48c64");
            let idle = show(|ui| {
                draw_picker(ui, metrics, [0xd4, 0x8c, 0x64], &mut hex_ok, true, None).rect
            });
            let bad = show(|ui| {
                draw_picker(
                    ui,
                    metrics,
                    [0xd4, 0x8c, 0x64],
                    &mut hex_bad,
                    true,
                    Some("Not a colour"),
                )
                .rect
            });
            let grey = show(|ui| {
                draw_picker(ui, metrics, [0x80, 0x80, 0x80], &mut hex_grey, true, None).rect
            });
            let disabled = show(|ui| {
                draw_picker(ui, metrics, [0xd4, 0x8c, 0x64], &mut hex_off, false, None).rect
            });
            assert_eq!(idle, bad);
            assert_eq!(idle, grey);
            assert_eq!(idle, disabled);
            assert_close(idle.width(), metrics.px(crate::COLOUR_PICKER_W));
            assert_close(idle.height(), metrics.px(crate::COLOUR_PICKER_H));
        }
    }

    #[test]
    fn hex_to_picker_to_hex_keeps_the_colour() {
        let metrics = Metrics::new(1.0);
        let colour = [0xd4, 0x8c, 0x64];
        let mut hex = String::from("#d48c64");
        show(|ui| {
            draw_picker(ui, metrics, colour, &mut hex, true, None);
        });
        assert_eq!(hex, "#d48c64");

        hex = String::from("#3366cc");
        let shown = show(|ui| draw_picker(ui, metrics, colour, &mut hex, true, None));
        assert_eq!(
            shown.intent,
            Some(ColourPickerIntent::Set([0x33, 0x66, 0xcc]))
        );
        let mut next = String::from("#3366cc");
        show(|ui| {
            draw_picker(ui, metrics, [0x33, 0x66, 0xcc], &mut next, true, None);
        });
        assert_eq!(next, "#3366cc");
    }

    #[test]
    fn a_wrong_hex_changes_nothing() {
        let metrics = Metrics::new(1.0);
        let mut hex = String::from("not-a-colour");
        let shown = show(|ui| {
            draw_picker(
                ui,
                metrics,
                [0xd4, 0x8c, 0x64],
                &mut hex,
                true,
                Some("Not a colour"),
            )
        });
        assert!(shown.intent.is_none());
        assert_eq!(hex, "not-a-colour");
    }

    #[test]
    fn grey_keeps_the_hue_for_the_shade_square() {
        let metrics = Metrics::new(1.0);
        let ctx = egui::Context::default();
        styled(&ctx);
        let mut hex = String::from("#d48c64");
        let mut colour = [0xd4, 0x8c, 0x64];
        let first = run_at(&ctx, 0.0, Vec::new(), &mut |ui| {
            draw_picker(ui, metrics, colour, &mut hex, true, None)
        });
        colour = [0x80, 0x80, 0x80];
        hex = String::from("#808080");
        run_at(&ctx, 0.02, Vec::new(), &mut |ui| {
            draw_picker(ui, metrics, colour, &mut hex, true, None)
        });
        // Top-right of the shade square: full saturation and value, so the colour is the hue.
        let shade = egui::Rect::from_min_size(
            first.rect.min + egui::vec2(metrics.px(12.0), metrics.px(12.0 + 18.0)),
            egui::vec2(metrics.px(crate::COLOUR_PICKER_W - 24.0), metrics.px(160.0)),
        );
        let aim = Pos2::new(shade.right() - 2.0, shade.top() + 2.0);
        let picked = run_at(&ctx, 0.04, click_at(aim), &mut |ui| {
            draw_picker(ui, metrics, colour, &mut hex, true, None)
        });
        let Some(ColourPickerIntent::Set(rgb)) = picked.intent else {
            panic!(
                "a click on the shade square sets a colour, got {:?}",
                picked.intent
            );
        };
        // The stored hue of #d48c64 is orange, not the red of hue 0.
        assert!(
            rgb[0] > rgb[2] && rgb[1] > rgb[2],
            "grey lost the orange hue: {rgb:?}"
        );
        assert!(rgb[0] > 200, "full value at the top of the shade: {rgb:?}");
    }

    #[test]
    fn colour_picker_hue_answers_the_keyboard() {
        let metrics = Metrics::new(1.0);
        let ctx = egui::Context::default();
        styled(&ctx);
        let mut hex = String::from("#ff0000");
        let mut paint =
            |ui: &mut egui::Ui| draw_picker(ui, metrics, [255, 0, 0], &mut hex, true, None);
        run_at(&ctx, 0.0, Vec::new(), &mut paint);
        // Shade, then hue.
        run_at(&ctx, 0.02, vec![key(egui::Key::Tab, true)], &mut paint);
        run_at(&ctx, 0.04, Vec::new(), &mut paint);
        run_at(&ctx, 0.06, vec![key(egui::Key::Tab, true)], &mut paint);
        run_at(&ctx, 0.08, Vec::new(), &mut paint);
        let moved = run_at(
            &ctx,
            0.10,
            vec![key(egui::Key::ArrowRight, true)],
            &mut paint,
        );
        assert!(
            matches!(moved.intent, Some(ColourPickerIntent::Set(_))),
            "arrows move a focused hue strip, got {:?}",
            moved.intent
        );
    }

    #[test]
    fn colour_picker_draws_a_focus_ring_and_reports_its_label() {
        let m = Metrics::new(1.0);
        let mut hex = String::from("#d48c64");
        assert_focus_ring_and_label("colour picker shade", "Shade", |ui| {
            draw_picker(ui, m, [0xd4, 0x8c, 0x64], &mut hex, true, None).rect
        });
    }
}

/// 15-ux/44: a dimmed button says why, under the pointer and with the keyboard on it, and
/// takes no click and no new room.
#[test]
fn a_dimmed_button_says_why_by_pointer_and_by_keyboard_focus() {
    fn painted(shape: &egui::Shape, text: &str) -> bool {
        match shape {
            egui::Shape::Text(shape) => shape.galley.text() == text,
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| painted(shape, text)),
            _ => false,
        }
    }
    let why = "Nada no ar";
    for keyboard in [false, true] {
        let ctx = egui::Context::default();
        let metrics = crate::Metrics::new(1.0);
        let mut time = 0.0;
        let mut frame = |events: Vec<egui::Event>, enabled: bool| {
            time += 1.0;
            let mut got = None;
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 300.0),
                    )),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = Some(
                        crate::Button::new("Congelar")
                            .enabled(enabled)
                            .why(why)
                            .show(ui, metrics, "freeze"),
                    );
                },
            );
            let shown = output
                .shapes
                .iter()
                .any(|clipped| painted(&clipped.shape, why));
            output.drop_without_applying_deltas();
            (got.expect("button"), shown)
        };
        let (lit, shown) = frame(Vec::new(), true);
        assert!(!shown);
        let events = if keyboard {
            vec![egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]
        } else {
            vec![egui::Event::PointerMoved(lit.rect.center())]
        };
        let mut seen = false;
        frame(events, false);
        for _ in 0..4 {
            let (dimmed, shown) = frame(Vec::new(), false);
            assert_eq!(dimmed.rect, lit.rect, "the tip moved the button");
            assert!(dimmed.intent.is_none());
            seen |= shown;
        }
        assert!(seen, "keyboard {keyboard}: the reason never showed");
    }
}
