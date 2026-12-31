//! Component gallery: every kit widget in every state, one section per component and one
//! column per state, in both languages and at both ends of the scale.
//!
//! Opened by the hidden `--kit-gallery` flag and checked headless by the fit test. The
//! widgets are the real ones; only the sample words live here. Intents are dropped: this is a
//! showcase, so nothing a click would do is wired up, except the three toggles at the top.

use super::ThemeExt;
use egui::{self, Align2, Rect, Vec2};

use super::buttons::BUTTON_W;
use super::draw::paint_text;
use super::icon::paint_icon;
use super::modal::DIALOG_H;
use super::modal::{DIALOG_W, WIDE_DIALOG_W};
use super::modal::{DialogSpec, card, paint_body};
use super::tokens::{Elevation, TextRole, radius, size, space};
use super::{
    Button, ChoiceGrid, ColourPicker, CommandKey, Icon, IconButton, MenuItem, MenuRoot, Metrics,
    Notice, NoticeTone, Progress, SegmentIntent, Segmented, ShortcutButton, Size, Slider,
    SliderRow, SliderScale, Switch, TextInput, Tone, Variant, Width, choice_grid, colour_picker,
    command_key, menu_header, menu_item, menu_root, notice, progress, segmented, shortcut_button,
    slider, slider_row, swatches, switch, text_input,
};
use super::{PositionBar, position_bar};

pub const ICON_CELL_W: f32 = 80.0;
pub const ICON_COLUMNS: usize = 10;

/// Width of one state column at scale 1.
const CELL_W: f32 = BUTTON_W;
/// Width of the column that names the component. Wide enough for the longest section name.
const NAME_W: f32 = BUTTON_W + space::XXL;
/// Window edge to first widget.
const MARGIN: f32 = space::XXL;

/// Interface language of the sample words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    PtBr,
    En,
}

/// A sample word in both languages.
#[derive(Clone, Copy)]
struct Word(&'static str, &'static str);

impl Word {
    fn get(self, language: Language) -> &'static str {
        match language {
            Language::PtBr => self.0,
            Language::En => self.1,
        }
    }
}

// States, as captions under a column.
const IDLE: Word = Word("repouso", "idle");
const ON: Word = Word("ligado", "on");
const WARM: Word = Word("quente", "warm");
const DISABLED: Word = Word("desativado", "disabled");
const LONG: Word = Word("longo", "long");
const OPEN: Word = Word("aberto", "open");
const STRONG: Word = Word("forte", "strong");
const CHECKED: Word = Word("marcado", "checked");
const UNCHECKED: Word = Word("desmarcado", "unchecked");
const SEPARATOR: Word = Word("separador", "separator");
const KEY: Word = Word("atalho", "shortcut");
const DANGER: Word = Word("perigo", "danger");
const HEADER: Word = Word("cabeçalho", "header");
const NONE: Word = Word("nenhum", "none");
const CHOSEN: Word = Word("escolhido", "chosen");
const EMPTY: Word = Word("vazio", "empty");
const FILLED: Word = Word("preenchido", "filled");
const PASSWORD: Word = Word("senha", "password");
const START: Word = Word("início", "start");
const MIDDLE: Word = Word("meio", "middle");
const END: Word = Word("fim", "end");
const INVALID: Word = Word("inválido", "invalid");
const GREY: Word = Word("cinza", "grey");
const LOG: Word = Word("log", "log");
const WARNING: Word = Word("aviso", "warning");
const THIRD_BUTTON: Word = Word("terceiro botão", "third button");
const ASIDE_LABEL: Word = Word("Remover também os itens", "Remove the items too");

// Labels worn by the widgets.
const LABEL: Word = Word("Ok", "Ok");
const LONG_LABEL: Word = Word(
    "Uma frase longa demais para caber neste controle sem reticências",
    "A sentence far too long to fit this control without an ellipsis",
);
const DISMISS_LABEL: Word = Word("Fechar", "Close");
const MENU_LABEL: Word = Word("Arquivo", "File");
const ITEM_LABEL: Word = Word("Abrir…", "Open…");
const HEADER_TITLE: Word = Word("Domingo, 21/12 · 19h", "Sunday 21/12 · 7 pm");
const HEADER_DETAIL: Word = Word("4 itens", "4 items");
const HINT: Word = Word("Digite aqui", "Type here");
const SAMPLE: Word = Word("Cântico novo", "New song");
const NOTICE_TEXT: Word = Word("Atualização disponível", "Update available");
const NOTICE_WARNING: Word = Word("Sem conexão com o OBS", "OBS is not connected");
const DIALOG_TITLE: Word = Word("Apagar a música?", "Delete the song?");
const DIALOG_BODY: Word = Word(
    "Ela sai da biblioteca e dos roteiros que a usam.",
    "It leaves the library and every run order that uses it.",
);
const CONFIRM_LABEL: Word = Word("Apagar", "Delete");
const CANCEL_LABEL: Word = Word("Cancelar", "Cancel");

// Sections.
const SECTION_SHORTCUT: Word = Word("Atalho", "Shortcut");
const SECTION_COMMAND: Word = Word("Comando", "Command");
const SECTION_MENU_ROOT: Word = Word("Raiz de menu", "Menu root");
const SECTION_MENU_ROOT_FLAT: Word = Word("Raiz plana", "Flat root");
const SECTION_MENU_ITEM: Word = Word("Item de menu", "Menu item");
const SECTION_MENU_VALUE: Word = Word("Valor e submenu", "Value and submenu");
const WITH_VALUE: Word = Word("com valor", "with value");
const WITH_CARET: Word = Word("com submenu", "with submenu");
const VALUE_SAMPLE: Word = Word("Ajustar", "Fit");
const CARET_SAMPLE: Word = Word("10 s", "10 s");
const SECTION_GRID: Word = Word("Grade de escolha", "Choice grid");
const SECTION_SEGMENTED: Word = Word("Segmentos", "Segmented");
const SECTION_KINDS: Word = Word("Tipos", "Kinds");
const KIND_ALL: Word = Word("Tudo", "All");
const KIND_SONGS: Word = Word("Letras", "Lyrics");
const KIND_LOOKS: Word = Word("Fundos animados", "Moving");
const KINDS_W: f32 = 320.0;
const SECTION_SWATCHES: Word = Word("Cores", "Swatches");
const SECTION_TEXT: Word = Word("Campo de texto", "Text field");
const SECTION_SLIDER: Word = Word("Controle deslizante", "Slider");
const SECTION_SLIDER_ROW: Word = Word("Linha de controle", "Slider row");
const SECTION_PICKER: Word = Word("Seletor de cor", "Colour picker");
const SECTION_POSITION: Word = Word("Barra de posição", "Position bar");
const ALL_VISIBLE: Word = Word("tudo visível", "all visible");
const HOVER: Word = Word("sobre", "hover");
const DRAG: Word = Word("arrastar", "drag");
const FOCUS: Word = Word("foco", "focus");
const SECTION_SWITCH: Word = Word("Interruptor", "Switch");
const SECTION_NOTICE: Word = Word("Aviso", "Notice");
const NOTICE_SAVED: Word = Word("Salvo", "Saved");
const NOTICE_ACTION: Word = Word("Desfazer", "Undo");
const CARD_HEADER: Word = Word("Seção", "Section");
const SUCCESS: Word = Word("sucesso", "success");
const SECTION_DIALOG: Word = Word("Confirmação", "Confirm dialog");
const SHORT: Word = Word("pequeno", "small");
const ICONIC: Word = Word("ícone", "icon");
const KEYED: Word = Word("com tecla", "keyed");
const KEY_FIRST: Word = Word("tecla antes, no ar", "key first, on air");
const SHORT_DISABLED: Word = Word("pequeno inativo", "small disabled");
const ICON_TIP: Word = Word("Apagar", "Delete");
const SECTION_ICONS: Word = Word("Ícones", "Icons");
const SECTION_DIALOG_OFF: Word = Word("Confirmação inerte", "Inert confirm");

/// One screen of the gallery. Each fits the design window without a scrollbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Buttons,
    Tones,
    Menus,
    Fields,
    Pickers,
    Notices,
    Chrome,
    Icons,
}

impl Page {
    pub const ALL: [Self; 8] = [
        Self::Buttons,
        Self::Tones,
        Self::Menus,
        Self::Fields,
        Self::Pickers,
        Self::Notices,
        Self::Chrome,
        Self::Icons,
    ];

    fn title(self) -> Word {
        match self {
            Self::Buttons => Word("Botões", "Buttons"),
            Self::Tones => Word("Tons de botão", "Button tones"),
            Self::Menus => Word("Menus e escolhas", "Menus and choices"),
            Self::Fields => Word("Campos", "Fields"),
            Self::Pickers => Word("Controles e cores", "Rows and colours"),
            Self::Notices => Word("Avisos", "Notices"),
            Self::Chrome => Word("Diálogos", "Dialogs"),
            Self::Icons => Word("Ícones", "Icons"),
        }
    }
}

/// The two ends of the interface scale the gallery is shown at.
pub const SCALES: [f32; 2] = [Metrics::MAX_SCALE, Metrics::MIN_SCALE];

/// What the gallery shows, and the text its fields hold.
#[derive(Debug)]
pub struct Gallery {
    pub page: Page,
    /// Index into [`SCALES`].
    pub scale: usize,
    pub language: Language,
    empty: String,
    filled: String,
    secret: String,
    hex_ok: String,
    hex_bad: String,
    hex_grey: String,
    hex_off: String,
}

impl Gallery {
    pub fn new(language: Language) -> Self {
        Self {
            page: Page::Buttons,
            scale: 0,
            language,
            empty: String::new(),
            filled: SAMPLE.get(language).to_owned(),
            secret: SAMPLE.get(language).to_owned(),
            hex_ok: String::from("#d48c64"),
            hex_bad: String::from("nope"),
            hex_grey: String::from("#808080"),
            hex_off: String::from("#d48c64"),
        }
    }

    pub fn metrics(&self) -> Metrics {
        Metrics::new(SCALES[self.scale.min(SCALES.len() - 1)])
    }

    /// Draws the toggles and the current page into `ui`.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let metrics = self.metrics();
        ui.painter()
            .rect_filled(ui.max_rect(), 0, ui.theme().surface.bg);
        ui.spacing_mut().item_spacing = Vec2::splat(metrics.space(space::SM));
        ui.add_space(metrics.px(MARGIN));
        ui.horizontal_top(|ui| {
            ui.add_space(metrics.px(MARGIN));
            ui.vertical(|ui| {
                self.toggles(ui, metrics);
                ui.add_space(metrics.space(space::XL));
                let cx = Cx {
                    metrics,
                    language: self.language,
                };
                match self.page {
                    Page::Buttons => buttons(ui, cx),
                    Page::Tones => tones(ui, cx),
                    Page::Menus => menus(ui, cx),
                    Page::Fields => self.fields(ui, cx),
                    Page::Pickers => self.pickers(ui, cx),
                    Page::Notices => notices(ui, cx),
                    Page::Chrome => chrome(ui, cx),
                    Page::Icons => icons(ui, cx),
                }
            });
        });
    }

    fn toggles(&mut self, ui: &mut egui::Ui, metrics: Metrics) {
        let language = self.language;
        ui.horizontal(|ui| {
            let pages = Page::ALL.map(|page| page.title().get(language));
            let picked = segmented(
                ui,
                metrics,
                "page",
                Segmented {
                    labels: &pages,
                    selected: Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0),
                    enabled: true,
                    width: CELL_W * Page::ALL.len() as f32,
                },
            );
            if let Some(SegmentIntent::Select(index)) = picked.intent {
                self.page = Page::ALL[index];
            }
            ui.add_space(metrics.space(space::XL));
            let scales = ["1", "0,75"];
            let picked = segmented(
                ui,
                metrics,
                "scale",
                Segmented {
                    labels: &scales,
                    selected: self.scale,
                    enabled: true,
                    width: CELL_W,
                },
            );
            if let Some(SegmentIntent::Select(index)) = picked.intent {
                self.scale = index;
            }
            ui.add_space(metrics.space(space::XL));
            let picked = segmented(
                ui,
                metrics,
                "language",
                Segmented {
                    labels: &["pt-BR", "en"],
                    selected: usize::from(self.language == Language::En),
                    enabled: true,
                    width: CELL_W,
                },
            );
            if let Some(SegmentIntent::Select(index)) = picked.intent {
                self.language = if index == 0 {
                    Language::PtBr
                } else {
                    Language::En
                };
            }
        });
    }

    fn fields(&mut self, ui: &mut egui::Ui, cx: Cx) {
        let Cx { metrics, language } = cx;
        let hint = HINT.get(language);
        fn field<'a>(
            text: &'a mut String,
            hint: &'a str,
            (on, enabled, password): (bool, bool, bool),
        ) -> TextInput<'a> {
            TextInput {
                text,
                hint,
                enabled,
                on,
                width: CELL_W,
                password,
                number: false,
                focus: false,
                select_all: false,
                invalid: false,
            }
        }
        let mut disabled = SAMPLE.get(language).to_owned();
        cx.row(ui, SECTION_TEXT, |ui| {
            cx.cell(ui, EMPTY, |ui| {
                text_input(
                    ui,
                    metrics,
                    "w",
                    field(&mut self.empty, hint, (false, true, false)),
                );
            });
            cx.cell(ui, FILLED, |ui| {
                text_input(
                    ui,
                    metrics,
                    "w",
                    field(&mut self.filled, hint, (false, true, false)),
                );
            });
            cx.cell(ui, ON, |ui| {
                let mut text = SAMPLE.get(language).to_owned();
                text_input(
                    ui,
                    metrics,
                    "w",
                    field(&mut text, hint, (true, true, false)),
                );
            });
            cx.cell(ui, DISABLED, |ui| {
                text_input(
                    ui,
                    metrics,
                    "w",
                    field(&mut disabled, hint, (false, false, false)),
                );
            });
            cx.cell(ui, PASSWORD, |ui| {
                text_input(
                    ui,
                    metrics,
                    "w",
                    field(&mut self.secret, hint, (false, true, true)),
                );
            });
        });
        cx.row(ui, SECTION_SLIDER, |ui| {
            let sample = |value, enabled| Slider {
                label: "Slider",
                value,
                enabled,
                width: CELL_W,
            };
            cx.cell(ui, START, |ui| {
                slider(ui, metrics, "w", sample(0.0, true));
            });
            cx.cell(ui, MIDDLE, |ui| {
                slider(ui, metrics, "w", sample(0.5, true));
            });
            cx.cell(ui, END, |ui| {
                slider(ui, metrics, "w", sample(1.0, true));
            });
            cx.cell(ui, DISABLED, |ui| {
                slider(ui, metrics, "w", sample(0.5, false));
            });
        });
        let position = |first, visible, enabled| PositionBar {
            label: SECTION_POSITION.get(language),
            total: 10,
            visible,
            first,
            height: size::ROW * 3.0,
            enabled,
        };
        cx.row(ui, SECTION_POSITION, |ui| {
            cx.cell(ui, START, |ui| {
                position_bar(ui, metrics, "w", position(0, 3, true));
            });
            cx.cell(ui, MIDDLE, |ui| {
                position_bar(ui, metrics, "w", position(3, 3, true));
            });
            cx.cell(ui, END, |ui| {
                position_bar(ui, metrics, "w", position(7, 3, true));
            });
            cx.cell(ui, ALL_VISIBLE, |ui| {
                position_bar(ui, metrics, "w", position(0, 10, true));
            });
            cx.cell(ui, HOVER, |ui| {
                position_bar(ui, metrics, "w", position(3, 3, true));
            });
            cx.cell(ui, DRAG, |ui| {
                position_bar(ui, metrics, "w", position(3, 3, true));
            });
            cx.cell(ui, FOCUS, |ui| {
                position_bar(ui, metrics, "focus", position(3, 3, true));
                ui.memory_mut(|memory| {
                    memory.request_focus(ui.scope_id().with("focus").with("hit"));
                });
            });
            cx.cell(ui, DISABLED, |ui| {
                position_bar(ui, metrics, "w", position(3, 3, false));
            });
        });
        cx.row(ui, SECTION_SWITCH, |ui| {
            let sample = |label, on, enabled| Switch {
                label,
                on,
                enabled,
                width: CELL_W,
            };
            let label = LABEL.get(language);
            cx.cell(ui, IDLE, |ui| {
                switch(ui, metrics, "w", sample(label, false, true));
            });
            cx.cell(ui, ON, |ui| {
                switch(ui, metrics, "w", sample(label, true, true));
            });
            cx.cell(ui, DISABLED, |ui| {
                switch(ui, metrics, "w", sample(label, true, false));
            });
            cx.cell(ui, LONG, |ui| {
                switch(
                    ui,
                    metrics,
                    "w",
                    sample(LONG_LABEL.get(language), false, true),
                );
            });
        });
    }

    fn pickers(&mut self, ui: &mut egui::Ui, cx: Cx) {
        let Cx { metrics, language } = cx;
        let row_w = 240.0;
        cx.row(ui, SECTION_SLIDER_ROW, |ui| {
            let label = match language {
                Language::PtBr => "Velocidade",
                Language::En => "Speed",
            };
            cx.wide_cell(ui, row_w, START, |ui| {
                slider_row(
                    ui,
                    metrics,
                    "w",
                    SliderRow {
                        label,
                        value: 2.0,
                        min: 2.0,
                        max: 60.0,
                        default: 16.0,
                        scale: SliderScale::Logarithmic,
                        text: "2 s",
                        widest: "60 s",
                        enabled: true,
                        width: row_w,
                    },
                );
            });
            cx.wide_cell(ui, row_w, MIDDLE, |ui| {
                slider_row(
                    ui,
                    metrics,
                    "w",
                    SliderRow {
                        label,
                        value: 16.0,
                        min: 2.0,
                        max: 60.0,
                        default: 16.0,
                        scale: SliderScale::Logarithmic,
                        text: "16 s",
                        widest: "60 s",
                        enabled: true,
                        width: row_w,
                    },
                );
            });
            cx.wide_cell(ui, row_w, LOG, |ui| {
                slider_row(
                    ui,
                    metrics,
                    "w",
                    SliderRow {
                        label,
                        value: 0.7,
                        min: 0.0,
                        max: 1.0,
                        default: 0.7,
                        scale: SliderScale::Linear,
                        text: "70 %",
                        widest: "100 %",
                        enabled: true,
                        width: row_w,
                    },
                );
            });
            cx.wide_cell(ui, row_w, DISABLED, |ui| {
                slider_row(
                    ui,
                    metrics,
                    "w",
                    SliderRow {
                        label,
                        value: 16.0,
                        min: 2.0,
                        max: 60.0,
                        default: 16.0,
                        scale: SliderScale::Logarithmic,
                        text: "16 s",
                        widest: "60 s",
                        enabled: false,
                        width: row_w,
                    },
                );
            });
        });
        cx.row(ui, SECTION_PICKER, |ui| {
            let title = match language {
                Language::PtBr => "Cor da luz",
                Language::En => "Light colour",
            };
            let hex_label = match language {
                Language::PtBr => "Código",
                Language::En => "Hex",
            };
            let error = match language {
                Language::PtBr => "Não é uma cor",
                Language::En => "Not a colour",
            };
            let shade = match language {
                Language::PtBr => "Tom",
                Language::En => "Shade",
            };
            let hue = match language {
                Language::PtBr => "Matiz",
                Language::En => "Hue",
            };
            let picker_w = super::COLOUR_PICKER_W;
            cx.wide_cell(ui, picker_w, IDLE, |ui| {
                colour_picker(
                    ui,
                    metrics,
                    "ok",
                    ColourPicker {
                        title,
                        colour: [0xd4, 0x8c, 0x64],
                        hex: &mut self.hex_ok,
                        hex_label,
                        hex_hint: "#8a4dff",
                        error,
                        shade_label: shade,
                        hue_label: hue,
                        enabled: true,
                    },
                );
            });
            cx.wide_cell(ui, picker_w, INVALID, |ui| {
                colour_picker(
                    ui,
                    metrics,
                    "bad",
                    ColourPicker {
                        title,
                        colour: [0xd4, 0x8c, 0x64],
                        hex: &mut self.hex_bad,
                        hex_label,
                        hex_hint: "#8a4dff",
                        error,
                        shade_label: shade,
                        hue_label: hue,
                        enabled: true,
                    },
                );
            });
            cx.wide_cell(ui, picker_w, GREY, |ui| {
                colour_picker(
                    ui,
                    metrics,
                    "grey",
                    ColourPicker {
                        title,
                        colour: [0x80, 0x80, 0x80],
                        hex: &mut self.hex_grey,
                        hex_label,
                        hex_hint: "#8a4dff",
                        error,
                        shade_label: shade,
                        hue_label: hue,
                        enabled: true,
                    },
                );
            });
            cx.wide_cell(ui, picker_w, DISABLED, |ui| {
                colour_picker(
                    ui,
                    metrics,
                    "off",
                    ColourPicker {
                        title,
                        colour: [0xd4, 0x8c, 0x64],
                        hex: &mut self.hex_off,
                        hex_label,
                        hex_hint: "#8a4dff",
                        error,
                        shade_label: shade,
                        hue_label: hue,
                        enabled: false,
                    },
                );
            });
        });
    }
}

/// What every section needs to draw itself.
#[derive(Clone, Copy)]
struct Cx {
    metrics: Metrics,
    language: Language,
}

impl Cx {
    /// A section: the component's name, then one column per state.
    fn row(self, ui: &mut egui::Ui, name: Word, columns: impl FnOnce(&mut egui::Ui)) {
        ui.push_id(name.0, |ui| {
            ui.horizontal_top(|ui| {
                let label = ui
                    .allocate_exact_size(
                        Vec2::new(self.metrics.px(NAME_W), self.metrics.px(size::CONTROL)),
                        egui::Sense::hover(),
                    )
                    .0;
                paint_text(
                    ui,
                    label,
                    name.get(self.language),
                    self.metrics.font(TextRole::Small),
                    ui.theme().text.soft,
                    Align2::LEFT_CENTER,
                );
                columns(ui);
            });
        });
    }

    /// One state: the widget, and under it the state's name.
    fn cell(self, ui: &mut egui::Ui, state: Word, widget: impl FnOnce(&mut egui::Ui)) {
        self.wide_cell(ui, CELL_W, state, widget);
    }

    fn wide_cell(
        self,
        ui: &mut egui::Ui,
        width: f32,
        state: Word,
        widget: impl FnOnce(&mut egui::Ui),
    ) {
        ui.push_id(state.0, |ui| {
            ui.vertical(|ui| {
                ui.set_max_width(self.metrics.px(width));
                widget(ui);
                let caption = ui
                    .allocate_exact_size(
                        Vec2::new(self.metrics.px(width), self.metrics.px(size::CAPTION_H)),
                        egui::Sense::hover(),
                    )
                    .0;
                paint_text(
                    ui,
                    caption,
                    state.get(self.language),
                    self.metrics.font(TextRole::Caption),
                    ui.theme().text.muted,
                    Align2::LEFT_CENTER,
                );
            });
        });
    }
}

fn buttons(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;
    let label = LABEL.get(language);

    cx.row(ui, SECTION_SHORTCUT, |ui| {
        let sample = |on, warm, enabled, strong| ShortcutButton {
            key: "F2",
            label,
            on,
            enabled,
            warm,
            width: CELL_W,
            strong,
        };
        cx.cell(ui, IDLE, |ui| {
            shortcut_button(ui, metrics, "w", sample(false, false, true, false));
        });
        cx.cell(ui, ON, |ui| {
            shortcut_button(ui, metrics, "w", sample(true, false, true, false));
        });
        cx.cell(ui, WARM, |ui| {
            shortcut_button(ui, metrics, "w", sample(true, true, true, false));
        });
        cx.cell(ui, STRONG, |ui| {
            shortcut_button(ui, metrics, "w", sample(false, false, true, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            shortcut_button(ui, metrics, "w", sample(false, false, false, false));
        });
    });
    cx.row(ui, SECTION_COMMAND, |ui| {
        let sample = |on, warm, enabled| CommandKey {
            key: "F5",
            word: label,
            widest: label,
            on,
            enabled,
            warm,
            height: 32.0,
            tip: "",
            word_ink: None,
        };
        cx.cell(ui, IDLE, |ui| {
            command_key(ui, metrics, "c", sample(false, false, true));
        });
        cx.cell(ui, ON, |ui| {
            command_key(ui, metrics, "c", sample(true, false, true));
        });
        cx.cell(ui, WARM, |ui| {
            command_key(ui, metrics, "c", sample(true, true, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            command_key(ui, metrics, "c", sample(false, false, false));
        });
    });
}

/// A gallery row: a variant and the tone that recolours a default one.
type Look = (Word, Variant, Option<Tone>);

const LOOKS: [Look; 7] = [
    (Word("Padrão", "Default"), Variant::Default, None),
    (Word("Secundário", "Secondary"), Variant::Secondary, None),
    (Word("Contorno", "Outline"), Variant::Outline, None),
    (Word("Fantasma", "Ghost"), Variant::Ghost, None),
    (
        Word("Destrutivo", "Destructive"),
        Variant::Destructive,
        None,
    ),
    (
        Word("Padrão verde", "Default, positive"),
        Variant::Default,
        Some(Tone::Positive),
    ),
    (
        Word("Padrão amarelo", "Default, emphasis"),
        Variant::Default,
        Some(Tone::Emphasis),
    ),
];

fn tinted<'a>(button: Button<'a>, tone: Option<Tone>) -> Button<'a> {
    match tone {
        Some(tone) => button.tone(tone),
        None => button,
    }
}

fn tinted_icon<'a>(button: IconButton<'a>, tone: Option<Tone>) -> IconButton<'a> {
    match tone {
        Some(tone) => button.tone(tone),
        None => button,
    }
}

/// Every variant at both sizes, with an icon and key, disabled and with a long label.
fn tones(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;
    let label = LABEL.get(language);
    let long = LONG_LABEL.get(language);
    for (name, variant, tone) in LOOKS {
        let fixed = Width::Fixed(CELL_W);
        cx.row(ui, name, |ui| {
            cx.cell(ui, IDLE, |ui| {
                tinted(Button::new(label), tone)
                    .variant(variant)
                    .width(fixed)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, SHORT, |ui| {
                tinted(Button::new(label), tone)
                    .variant(variant)
                    .size(Size::Sm)
                    .width(fixed)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, DISABLED, |ui| {
                tinted(Button::new(label), tone)
                    .variant(variant)
                    .width(fixed)
                    .enabled(false)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, SHORT_DISABLED, |ui| {
                tinted(Button::new(label), tone)
                    .variant(variant)
                    .size(Size::Sm)
                    .width(fixed)
                    .enabled(false)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, KEYED, |ui| {
                tinted(Button::new(label), tone)
                    .variant(variant)
                    .icon(Icon::Check)
                    .key("F1")
                    .on(true)
                    .width(fixed)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, KEY_FIRST, |ui| {
                tinted(Button::new(label), tone)
                    .variant(variant)
                    .key_first("1")
                    .on(true)
                    .warm(true)
                    .width(fixed)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, LONG, |ui| {
                tinted(Button::new(long), tone)
                    .variant(variant)
                    .width(Width::Fill)
                    .show(ui, metrics, "w");
            });
            cx.cell(ui, ICONIC, |ui| {
                ui.horizontal(|ui| {
                    let tip = ICON_TIP.get(language);
                    tinted_icon(IconButton::new(Icon::Trash, tip), tone)
                        .variant(variant)
                        .on(true)
                        .show(ui, metrics, "md");
                    tinted_icon(IconButton::new(Icon::Trash, tip), tone)
                        .variant(variant)
                        .size(Size::Sm)
                        .enabled(false)
                        .show(ui, metrics, "sm");
                });
            });
        });
    }
}

fn menus(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;

    cx.row(ui, SECTION_MENU_ROOT, |ui| {
        let sample = |open, on| MenuRoot {
            label: MENU_LABEL.get(language),
            open,
            on,
            caret: true,
            width: CELL_W,
            height: size::CONTROL,
            radius: radius::MD,
        };
        cx.cell(ui, IDLE, |ui| {
            menu_root(ui, metrics, "w", sample(false, false));
        });
        cx.cell(ui, CHOSEN, |ui| {
            menu_root(ui, metrics, "w", sample(false, true));
        });
        cx.cell(ui, OPEN, |ui| {
            menu_root(ui, metrics, "w", sample(true, true));
        });
    });

    cx.row(ui, SECTION_MENU_ROOT_FLAT, |ui| {
        let flat = MenuRoot {
            label: MENU_LABEL.get(language),
            open: false,
            on: false,
            caret: false,
            width: CELL_W,
            height: size::CONTROL,
            radius: radius::MD,
        };
        cx.cell(ui, IDLE, |ui| {
            menu_root(ui, metrics, "flat", flat);
        });
        cx.cell(ui, IDLE, |ui| {
            let label = ITEM_LABEL.get(language);
            crate::button::menu_detail_item(
                ui,
                metrics,
                "detail",
                Icon::MusicNote,
                label,
                label,
                CELL_W,
            );
        });
    });

    cx.row(ui, SECTION_MENU_ITEM, |ui| {
        let sample = |check, enabled, separator| MenuItem {
            label: ITEM_LABEL.get(language),
            key: None,
            value: None,
            check,
            enabled,
            width: CELL_W,
            separator,
            danger: false,
            caret: false,
        };
        cx.cell(ui, IDLE, |ui| {
            menu_item(ui, metrics, "w", sample(None, true, false));
        });
        cx.cell(ui, UNCHECKED, |ui| {
            menu_item(ui, metrics, "w", sample(Some(false), true, false));
        });
        cx.cell(ui, CHECKED, |ui| {
            menu_item(ui, metrics, "w", sample(Some(true), true, false));
        });
        cx.cell(ui, DISABLED, |ui| {
            menu_item(ui, metrics, "w", sample(None, false, false));
        });
        cx.cell(ui, SEPARATOR, |ui| {
            menu_item(ui, metrics, "w", sample(None, true, true));
        });
        cx.cell(ui, KEY, |ui| {
            let item = MenuItem {
                key: Some("Ctrl+N"),
                ..sample(None, true, false)
            };
            menu_item(ui, metrics, "w", item);
        });
        cx.cell(ui, DANGER, |ui| {
            let item = MenuItem {
                danger: true,
                ..sample(None, true, false)
            };
            menu_item(ui, metrics, "w", item);
        });
        cx.cell(ui, HEADER, |ui| {
            menu_header(
                ui,
                metrics,
                CELL_W,
                HEADER_TITLE.get(language),
                HEADER_DETAIL.get(language),
            );
        });
    });

    cx.row(ui, SECTION_MENU_VALUE, |ui| {
        cx.cell(ui, WITH_VALUE, |ui| {
            menu_item(
                ui,
                metrics,
                "value",
                MenuItem {
                    label: ITEM_LABEL.get(language),
                    key: None,
                    value: Some(VALUE_SAMPLE.get(language)),
                    check: None,
                    enabled: true,
                    width: CELL_W,
                    separator: false,
                    danger: false,
                    caret: false,
                },
            );
        });
        cx.cell(ui, WITH_CARET, |ui| {
            menu_item(
                ui,
                metrics,
                "caret",
                MenuItem {
                    label: ITEM_LABEL.get(language),
                    key: None,
                    value: Some(CARET_SAMPLE.get(language)),
                    check: None,
                    enabled: true,
                    width: CELL_W,
                    separator: false,
                    danger: false,
                    caret: true,
                },
            );
        });
    });

    cx.row(ui, SECTION_GRID, |ui| {
        let labels = ["1", "2", "3", "4"];
        let sample = |selected, enabled| ChoiceGrid {
            labels: &labels,
            selected,
            columns: 2,
            enabled,
            item_enabled: &[],
            width: CELL_W,
        };
        cx.cell(ui, NONE, |ui| {
            choice_grid(ui, metrics, "w", sample(None, true));
        });
        cx.cell(ui, CHOSEN, |ui| {
            choice_grid(ui, metrics, "w", sample(Some(2), true));
        });
        cx.cell(ui, DISABLED, |ui| {
            choice_grid(ui, metrics, "w", sample(Some(2), false));
        });
    });

    cx.row(ui, SECTION_SEGMENTED, |ui| {
        let labels = ["1", "2", "3"];
        let sample = |selected, enabled| Segmented {
            labels: &labels,
            selected,
            enabled,
            width: CELL_W,
        };
        cx.cell(ui, START, |ui| {
            segmented(ui, metrics, "w", sample(0, true));
        });
        cx.cell(ui, END, |ui| {
            segmented(ui, metrics, "w", sample(2, true));
        });
        cx.cell(ui, DISABLED, |ui| {
            segmented(ui, metrics, "w", sample(1, false));
        });
    });

    cx.row(ui, SECTION_KINDS, |ui| {
        let labels = [KIND_ALL, KIND_SONGS, KIND_LOOKS].map(|word| word.get(cx.language));
        let sample = |selected, empty| super::Kinds {
            labels: &labels,
            selected,
            empty,
            width: KINDS_W,
        };
        cx.cell(ui, START, |ui| {
            super::kinds(ui, metrics, "k", sample(0, &[]));
        });
        cx.cell(ui, END, |ui| {
            super::kinds(ui, metrics, "k", sample(2, &[false, true, false]));
        });
    });

    cx.row(ui, SECTION_SWATCHES, |ui| {
        let colors = [
            super::color_from_rgba([5, 8, 26, 255]),
            super::color_from_rgba([59, 108, 255, 255]),
            super::color_from_rgba([138, 77, 255, 255]),
        ];
        let other = Word("Outra…", "Other…").get(cx.language);
        let sample = |chosen, enabled| super::Swatches {
            colors: &colors,
            chosen,
            names: &[],
            other_label: other,
            enabled,
        };
        let wide = super::Swatches::width(colors.len()) + space::XS;
        cx.wide_cell(ui, wide, START, |ui| {
            swatches(ui, metrics, "w", sample(Some(0), true));
        });
        cx.wide_cell(ui, wide, CHOSEN, |ui| {
            swatches(ui, metrics, "w", sample(Some(2), true));
        });
        cx.wide_cell(ui, wide, NONE, |ui| {
            swatches(ui, metrics, "w", sample(None, true));
        });
        cx.wide_cell(ui, wide, DISABLED, |ui| {
            swatches(ui, metrics, "w", sample(Some(1), false));
        });
    });
}

/// Every icon of the font, in a grid, over the text colour.
fn icons(ui: &mut egui::Ui, cx: Cx) {
    let metrics = cx.metrics;
    cx.row(ui, SECTION_ICONS, |ui| {
        ui.vertical(|ui| {
            for line in Icon::ALL.chunks(ICON_COLUMNS) {
                ui.horizontal_top(|ui| {
                    for icon in line {
                        let name = Word(icon.name(), icon.name());
                        cx.wide_cell(ui, ICON_CELL_W, name, |ui| {
                            let size =
                                Vec2::new(metrics.px(ICON_CELL_W), metrics.px(size::CONTROL));
                            let rect = ui.allocate_exact_size(size, egui::Sense::hover()).0;
                            paint_icon(ui, rect, *icon, metrics, ui.theme().text.primary);
                        });
                    }
                });
            }
        });
    });
}

fn notices(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;

    cx.row(ui, SECTION_NOTICE, |ui| {
        let sample = |text, warning, enabled| Notice {
            text,
            enabled,
            close_label: DISMISS_LABEL.get(language),
            tone: if warning {
                NoticeTone::Warning
            } else {
                NoticeTone::Info
            },
            action: None,
            count: None,
        };
        let text = NOTICE_TEXT.get(language);
        let warning = NOTICE_WARNING.get(language);
        cx.wide_cell(ui, CELL_W * 1.5, IDLE, |ui| {
            notice(ui, metrics, "w", sample(text, false, true));
        });
        cx.wide_cell(ui, CELL_W * 1.5, WARNING, |ui| {
            notice(ui, metrics, "w", sample(warning, true, true));
        });
        cx.wide_cell(ui, CELL_W * 1.5, DISABLED, |ui| {
            notice(ui, metrics, "w", sample(text, false, false));
        });
        cx.wide_cell(ui, CELL_W, IDLE, |ui| {
            progress(
                ui,
                metrics,
                "progress",
                Progress {
                    text,
                    fraction: 0.4,
                    cancel_label: NOTICE_ACTION.get(language),
                },
            );
        });
        cx.wide_cell(ui, CELL_W * 1.5, SUCCESS, |ui| {
            notice(
                ui,
                metrics,
                "success",
                Notice {
                    text: NOTICE_SAVED.get(language),
                    enabled: true,
                    close_label: DISMISS_LABEL.get(language),
                    tone: NoticeTone::Success,
                    action: Some(NOTICE_ACTION.get(language)),
                    count: None,
                },
            );
        });
    });
}

fn chrome(ui: &mut egui::Ui, cx: Cx) {
    let Cx { metrics, language } = cx;

    // The card inside the frame a modal gives it, without the backdrop.
    let place = |ui: &mut egui::Ui, confirm_on, enabled, aside: Option<&str>| {
        let width = if aside.is_some() {
            WIDE_DIALOG_W
        } else {
            DIALOG_W
        };
        let size = Vec2::new(metrics.px(width), metrics.px(DIALOG_H));
        let bounds = Rect::from_min_size(ui.cursor().min, size);
        ui.scope_builder(egui::UiBuilder::new().max_rect(bounds), |ui| {
            Elevation::Overlay
                .frame(metrics, &ui.theme())
                .show(ui, |ui| {
                    let spec = DialogSpec {
                        title: DIALOG_TITLE.get(language),
                        confirm_label: CONFIRM_LABEL.get(language),
                        cancel_label: CANCEL_LABEL.get(language),
                        variant: if confirm_on {
                            Variant::Default
                        } else {
                            Variant::Secondary
                        },
                        enabled,
                        confirm_enabled: true,
                        single: false,
                        aside,
                    };
                    card(ui, metrics, spec, false, |ui, room| {
                        paint_body(ui, metrics, room, DIALOG_BODY.get(language));
                    });
                });
        });
    };
    cx.row(ui, SECTION_DIALOG, |ui| {
        cx.wide_cell(ui, DIALOG_W, IDLE, |ui| place(ui, false, true, None));
        cx.wide_cell(ui, WIDE_DIALOG_W, THIRD_BUTTON, |ui| {
            place(ui, true, true, Some(ASIDE_LABEL.get(language)));
        });
    });
    cx.row(ui, SECTION_DIALOG_OFF, |ui| {
        cx.wide_cell(ui, DIALOG_W, DISABLED, |ui| place(ui, false, false, None));
        cx.wide_cell(ui, CELL_W * 1.5, IDLE, |ui| {
            let rect = Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(
                    metrics.px(CELL_W * 1.5),
                    metrics.px(size::ROW) + metrics.px(2.0),
                ),
            );
            ui.allocate_rect(rect, egui::Sense::hover());
            super::sheet::Card::new().show(ui, metrics, rect, "card", |ui, room| {
                let mut cut = super::Cut::new(room);
                let header = cut.top(metrics.px(size::CAPTION_H));
                ui.scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
                    super::section_header(ui, metrics, "header", CARD_HEADER.get(language));
                });
            });
        });
    });
}

#[cfg(test)]
mod tests;
