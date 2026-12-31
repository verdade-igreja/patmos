//! Operator-window text, from the Fluent catalogs in `i18n/`.
//!
//! [`Tr`] looks up the chosen language, then English, then returns the id. pt-BR is the default.
//! Placeables are plain strings: bundles do not insert Unicode bidi isolation marks, which would
//! show up in the window.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

const PT_BR: &str = include_str!("../i18n/pt-BR.ftl");
const EN: &str = include_str!("../i18n/en.ftl");

type Bundle = FluentBundle<FluentResource>;

/// The catalogs for one run of the operator window.
pub struct Tr {
    primary: Bundle,
    english: Bundle,
    /// pt-BR writes one decimal place as `12,5`. English writes `12.5`.
    decimal_comma: bool,
    lang: &'static str,
}

impl Tr {
    /// `en` selects English. Any other tag, including `pt-BR`, selects Brazilian Portuguese.
    pub fn new(lang: &str) -> Self {
        if lang == "en" {
            Self::from_sources("en", EN, EN)
        } else {
            Self::from_sources("pt-BR", PT_BR, EN)
        }
    }

    /// `primary` is the chosen language's source. `english` is the fallback catalog.
    fn from_sources(lang: &str, primary: &str, english: &str) -> Self {
        Self {
            primary: bundle(lang, primary),
            english: bundle("en", english),
            decimal_comma: lang == "pt-BR",
            lang: if lang == "en" { "en" } else { "pt-BR" },
        }
    }

    /// The language tag in use: `en` or `pt-BR`.
    pub fn lang(&self) -> &'static str {
        self.lang
    }

    /// One decimal place. pt-BR uses a comma; English uses a point.
    pub fn decimal(&self, value: f64) -> String {
        self.places(value, 1)
    }

    /// `places` digits after the decimal mark. pt-BR uses a comma; English uses a point.
    pub fn places(&self, value: f64, places: usize) -> String {
        let text = format!("{value:.places$}");
        if self.decimal_comma {
            text.replace('.', ",")
        } else {
            text
        }
    }

    /// The message `id`, or `id` itself when neither catalog defines it.
    pub fn t(&self, id: &str) -> String {
        self.t_args(id, &[])
    }

    /// Like [`Self::t`], substituting named placeables. Values are inserted as text.
    pub fn t_args(&self, id: &str, args: &[(&str, String)]) -> String {
        let mut fluent_args = FluentArgs::new();
        for (name, value) in args {
            fluent_args.set(*name, value.as_str());
        }
        self.lookup(id, Some(&fluent_args))
    }

    /// Like [`Self::t`], with `$count` as a number so the catalog can select `[0]`, `[1]`, or a plural.
    pub fn t_count(&self, id: &str, count: usize) -> String {
        self.t_numbers(id, &[("count", count)])
    }

    /// Like [`Self::t_args`], with each value as a number so the catalog can select a plural.
    pub fn t_numbers(&self, id: &str, args: &[(&str, usize)]) -> String {
        let mut fluent_args = FluentArgs::new();
        for (name, value) in args {
            fluent_args.set(*name, *value as f64);
        }
        self.lookup(id, Some(&fluent_args))
    }

    fn lookup(&self, id: &str, args: Option<&FluentArgs<'_>>) -> String {
        if let Some(text) = format_message(&self.primary, id, args) {
            return text;
        }
        if let Some(text) = format_message(&self.english, id, args) {
            return text;
        }
        id.to_owned()
    }
}

fn bundle(lang: &str, source: &str) -> Bundle {
    let mut bundle = FluentBundle::new(vec![language(lang)]);
    bundle.set_use_isolating(false);
    if let Ok(resource) = FluentResource::try_new(source.to_owned()) {
        // A duplicate id is a catalog bug; the parity test catches it. Ignoring the error keeps
        // a bad catalog from stopping startup: missing messages come back as their ids.
        let _ = bundle.add_resource(resource);
    }
    bundle
}

fn language(tag: &str) -> LanguageIdentifier {
    tag.parse()
        .unwrap_or_else(|_| "en".parse().expect("en is a valid language tag"))
}

fn format_message(bundle: &Bundle, id: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
    let pattern = bundle.get_message(id)?.value()?;
    let mut errors = Vec::new();
    Some(
        bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use fluent_syntax::ast;
    use fluent_syntax::parser;

    use super::*;

    fn message_ids(file: &str, source: &str) -> BTreeSet<String> {
        let resource = match parser::parse(source) {
            Ok(resource) => resource,
            Err((_, errors)) => {
                let detail = errors
                    .iter()
                    .map(|err| format!("{err} at {:?}", err.pos))
                    .collect::<Vec<_>>()
                    .join("; ");
                panic!("{file} failed to parse: {detail}");
            }
        };
        let mut ids = BTreeSet::new();
        for entry in resource.body {
            let ast::Entry::Message(message) = entry else {
                continue;
            };
            let id = message.id.name;
            assert!(message.value.is_some(), "{file} message {id} has no value");
            assert!(
                ids.insert(id.to_owned()),
                "{file} defines {id} more than once"
            );
        }
        ids
    }

    #[test]
    fn catalogs_parse_and_define_the_same_ids() {
        let pt = message_ids("pt-BR.ftl", PT_BR);
        let en = message_ids("en.ftl", EN);
        assert!(!pt.is_empty(), "pt-BR.ftl has no messages");
        assert!(!en.is_empty(), "en.ftl has no messages");
        let missing_in_pt: Vec<_> = en.difference(&pt).collect();
        let missing_in_en: Vec<_> = pt.difference(&en).collect();
        assert!(
            missing_in_pt.is_empty() && missing_in_en.is_empty(),
            "missing in pt-BR: {missing_in_pt:?}; missing in en: {missing_in_en:?}"
        );
    }

    #[test]
    fn missing_id_returns_the_id() {
        let tr = Tr::from_sources("pt-BR", "present = Presente\n", "present = Present\n");
        assert_eq!(tr.t("no-such-message"), "no-such-message");
        assert_eq!(
            tr.t_args("also-missing", &[("n", "1".into())]),
            "also-missing"
        );
    }

    #[test]
    fn pt_br_uses_an_id_that_exists_only_in_english() {
        let tr = Tr::from_sources(
            "pt-BR",
            "local = Local\n",
            "local = English local\nonly-en = Only in English\ngreet = Hello { $name }\n",
        );
        assert_eq!(tr.t("only-en"), "Only in English");
        assert_eq!(tr.t("local"), "Local");
        assert_eq!(tr.t_args("greet", &[("name", "Ada".into())]), "Hello Ada");
    }

    #[test]
    fn pt_br_keeps_the_operator_wording() {
        let tr = Tr::new("pt-BR");
        assert_eq!(tr.t("app-title"), "Patmos");
        assert_eq!(tr.t("output-title"), "Patmos — Saída");
        assert_eq!(tr.t("nothing-live"), "Nada no ar");
        assert_eq!(
            tr.t("preview-mode-tip"),
            "Clique mostra na prévia; duplo clique põe no ar"
        );
        assert_eq!(tr.t("library-search"), "Buscar em toda a biblioteca");
        assert_eq!(tr.t("monitor"), "Monitor");
        assert_eq!(tr.t("arrangement-full"), "Arranjo completo");
        assert_eq!(tr.t("video-play"), "Reproduzir");
        assert_eq!(tr.t("video-pause"), "Pausar");
        assert_eq!(tr.t("video-restart"), "Reiniciar");
        assert_eq!(tr.t("video-end"), "Ao terminar");
        assert_eq!(tr.t("video-end-background"), "Voltar ao fundo");
        assert_eq!(tr.t("video-end-loop"), "Repetir");
        assert_eq!(tr.t("video-end-hold"), "Manter último quadro");
        assert_eq!(tr.t("media-add-run"), "Adicionar ao roteiro");
        assert_eq!(tr.t("previous"), "← Anterior");
        assert_eq!(tr.t("next"), "Próximo →");
        assert_eq!(tr.t("black"), "Preto (B)");
        assert_eq!(tr.t("clear-text"), "Limpar texto (T)");
        assert_eq!(tr.t("clear-background"), "Limpar fundo (G)");
        assert_eq!(tr.t("black-short"), "Preto");
        assert_eq!(tr.t("clear-text-short"), "Limpar texto");
        assert_eq!(tr.t("clear-background-short"), "Limpar fundo");
        assert_eq!(tr.t("shortcut-reset"), "Limpar tudo");
        assert_eq!(tr.t("reset-done"), "Tudo saiu da tela");
        assert_eq!(tr.t("key-black"), "B");
        assert_eq!(tr.t("key-clear-text"), "T");
        assert_eq!(tr.t("key-clear-background"), "G");
        assert_eq!(tr.t("song-graph"), "Grafo da música");
        assert_eq!(tr.t("graph-hint"), "Clique numa seção para pular");
        assert_eq!(tr.t("arrangement"), "Arranjo");
        assert_eq!(tr.t("new-song"), "Nova música");
        assert_eq!(tr.t("edit-arrangement"), "Editar arranjo");
        assert_eq!(tr.t("edit-slide"), "✎");
        assert_eq!(tr.t("unsynced"), "não enviado");
        assert_eq!(tr.t("notice-slide-edit"), "não foi possível salvar o slide");
        assert_eq!(tr.t("chip-add-section"), "+ seção");
        assert_eq!(tr.t("restore-arrangement"), "Restaurar");
        assert_eq!(tr.t("song-error-empty-title"), "Dê um título à música.");
        assert_eq!(
            tr.t("song-error-bad-title"),
            "O título não pode começar ou terminar com espaço em branco, nem ter uma quebra de linha."
        );
        assert_eq!(
            tr.t_args("song-error-bad-section-name", &[("section", "2".into())]),
            "O nome da seção 2 não pode começar ou terminar com espaço em branco, nem ter uma quebra de linha."
        );
        assert_eq!(
            tr.t_args("song-error-bad-extra-name", &[("name", "title".into())]),
            "O cabeçalho \"title\" não pode ser usado."
        );
        assert_eq!(
            tr.t_args("song-error-bad-label", &[("label", "V1".into())]),
            "O rótulo \"V1\" precisa ter de 1 a 8 letras ou números."
        );
        assert_eq!(tr.t("instrumental"), "Instrumental");
        assert_eq!(tr.t("list-joiner"), " · ");
        assert_eq!(
            tr.t_args("section-default-name", &[("n", "2".into())]),
            "Seção 2"
        );
        assert_eq!(
            tr.t_args("output-size", &[("size", "1920×1080".into())]),
            "Saída 1920×1080"
        );
        assert_eq!(tr.t_args("output-size", &[("size", "—".into())]), "Saída —");
        assert_eq!(
            tr.t_args("live", &[("size", "1920×1080".into())]),
            "No ar · 1920×1080"
        );
        assert_eq!(tr.t("preview-mode"), "Modo prévia");
        assert_eq!(
            tr.t_args(
                "step-heading",
                &[("n", "1".into()), ("name", "Verso 1".into())]
            ),
            "1. Verso 1"
        );
        assert_eq!(tr.t_args("stress-row", &[("row", "3".into())]), "stress 3");
        assert_eq!(
            tr.t_args(
                "background-too-large",
                &[
                    ("path", "big.png".into()),
                    ("width", "9000".into()),
                    ("height", "100".into()),
                ]
            ),
            "background: big.png: larger than 8192 px on a side (9000x100)"
        );
        assert_eq!(
            tr.t_args(
                "background-error",
                &[("path", "bg.png".into()), ("error", "not a png".into())]
            ),
            "background: bg.png: not a png"
        );
    }

    #[test]
    fn english_reads_as_english() {
        let tr = Tr::new("en");
        assert_eq!(tr.t("output-title"), "Patmos — Output");
        assert_eq!(tr.t("nothing-live"), "Off air");
        assert_eq!(tr.t("library-search"), "Search the whole library");
        assert_eq!(tr.t("previous"), "← Previous");
        assert_eq!(tr.t("next"), "Next →");
        assert_eq!(tr.t("clear-text"), "Clear text (T)");
        assert_eq!(tr.t("clear-background"), "Clear background (G)");
        assert_eq!(tr.t("shortcut-reset"), "Clear all");
        assert_eq!(tr.t("reset-done"), "Everything left the screen");
        assert_eq!(tr.t("song-graph"), "Song graph");
        assert_eq!(tr.t("graph-hint"), "Click a section to jump");
        assert_eq!(tr.t("arrangement-full"), "Full arrangement");
        assert_eq!(tr.t("video-play"), "Play");
        assert_eq!(tr.t("video-pause"), "Pause");
        assert_eq!(tr.t("video-restart"), "Restart");
        assert_eq!(tr.t("video-end"), "When it ends");
        assert_eq!(tr.t("video-end-background"), "Return to the background");
        assert_eq!(tr.t("video-end-loop"), "Repeat");
        assert_eq!(tr.t("video-end-hold"), "Hold the last frame");
        assert_eq!(tr.t("media-add-run"), "Add to the run order");
        assert_eq!(tr.t("new-song"), "New song");
        assert_eq!(tr.t("edit-arrangement"), "Edit arrangement");
        assert_eq!(tr.t("chip-add-section"), "+ section");
        assert_eq!(tr.t("restore-arrangement"), "Restore");
        assert_eq!(tr.t("discard-new-song"), "Discard the new song?");
        assert_eq!(tr.t("song-error-empty-title"), "Give the song a title.");
        assert_eq!(
            tr.t("song-error-bad-key"),
            "The key cannot start or end with whitespace, or contain a line break."
        );
        assert_eq!(
            tr.t_args("song-error-bad-extra-value", &[("index", "2".into())]),
            "The value of header 2 cannot start or end with whitespace, or contain a line break."
        );
        assert_eq!(tr.t("badge-clear-text"), "No text");
        assert_eq!(tr.t("badge-clear-background"), "No background");
        assert_eq!(
            tr.t_args("section-default-name", &[("n", "2".into())]),
            "Section 2"
        );
        assert_eq!(
            tr.t_args("live", &[("size", "1920×1080".into())]),
            "On air · 1920×1080"
        );
        assert_eq!(tr.t("preview-mode"), "Preview mode");
        assert_eq!(
            tr.t_args("output-size", &[("size", "—".into())]),
            "Output —"
        );
        assert_eq!(tr.t("no-such-message"), "no-such-message");
    }

    #[test]
    fn media_tab_uses_the_spec_wording() {
        let pt = Tr::new("pt-BR");
        assert_eq!(pt.t("media"), "Mídia");
        assert_eq!(pt.t("media-import"), "Importar mídia…");
        assert_eq!(
            pt.t("media-empty"),
            "Nenhuma mídia. Arraste imagens ou vídeos para cá."
        );
        assert_eq!(pt.t("media-use-event"), "Usar como fundo do evento");
        assert_eq!(pt.t("media-use-item"), "Usar como fundo deste item");
        assert_eq!(pt.t("media-delete"), "Excluir");
        assert_eq!(
            pt.t_count("media-delete-uses", 0),
            "Nenhum item do roteiro usa esta mídia."
        );
        assert_eq!(
            pt.t_count("media-delete-uses", 1),
            "1 item do roteiro usa esta mídia e sairá do roteiro."
        );
        assert_eq!(
            pt.t_count("media-delete-uses", 3),
            "3 itens do roteiro usam esta mídia e sairão do roteiro."
        );
        assert_eq!(pt.t("media-choose"), "Escolha o fundo do evento");
        assert_eq!(pt.t("media-change"), "Trocar fundo…");
        assert_eq!(pt.t("media-remove"), "Tirar fundo");

        let en = Tr::new("en");
        assert_eq!(en.t("media"), "Media");
        assert_eq!(en.t("media-import"), "Import media…");
        assert_eq!(en.t("media-empty"), "No media. Drop images or videos here.");
        assert_eq!(en.t("media-use-event"), "Use as event background");
        assert_eq!(en.t("media-use-item"), "Use as this item's background");
        assert_eq!(
            en.t_count("media-delete-uses", 0),
            "No run-order item uses this media."
        );
        assert_eq!(
            en.t_count("media-delete-uses", 1),
            "1 run-order item uses this media and will be removed."
        );
        assert_eq!(
            en.t_count("media-delete-uses", 2),
            "2 run-order items use this media and will be removed."
        );
        assert_eq!(en.t("media-choose"), "Choose the event background");
        assert_eq!(en.t("media-change"), "Change background…");
        assert_eq!(en.t("media-remove"), "Remove background");
    }

    #[test]
    fn quick_background_strip_uses_the_spec_wording() {
        let pt = Tr::new("pt-BR");
        assert_eq!(pt.t("background-quick"), "Fundo rápido");
        assert_eq!(pt.t("background-quick-default"), "Padrão");
        assert_eq!(
            pt.t("background-quick-empty"),
            "Importe imagens ou vídeos na aba Mídia"
        );

        let en = Tr::new("en");
        assert_eq!(en.t("background-quick"), "Quick background");
        assert_eq!(en.t("background-quick-default"), "Default");
        assert_eq!(
            en.t("background-quick-empty"),
            "Import images or videos in the Mídia tab"
        );
    }

    #[test]
    fn template_pickers_and_formatting_use_the_spec_wording() {
        let pt = Tr::new("pt-BR");
        assert_eq!(
            pt.t_args("event-template", &[("name", "Padrão".into())]),
            "Aparência do evento: Padrão"
        );
        assert_eq!(
            pt.t_args("item-template", &[("name", "Culto".into())]),
            "Aparência: Culto"
        );
        assert_eq!(pt.t("item-template-event"), "Usar a do evento");
        assert_eq!(pt.t("format-bold"), "B");
        assert_eq!(pt.t("format-italic"), "I");
        assert_eq!(pt.t("format-emphasis"), "★");
        assert_eq!(pt.t("format-bold-tip"), "Negrito (Ctrl+B)");
        assert_eq!(pt.t("format-italic-tip"), "Itálico (Ctrl+I)");
        assert_eq!(pt.t("format-emphasis-tip"), "Ênfase (Ctrl+E)");

        let en = Tr::new("en");
        assert_eq!(
            en.t_args("event-template", &[("name", "Standard".into())]),
            "Event text look: Standard"
        );
        assert_eq!(
            en.t_args("item-template", &[("name", "Evening".into())]),
            "Text look: Evening"
        );
        assert_eq!(en.t("item-template-event"), "Use the event's");
        assert_eq!(en.t("format-bold-tip"), "Bold (Ctrl+B)");
        assert_eq!(en.t("format-italic-tip"), "Italic (Ctrl+I)");
        assert_eq!(en.t("format-emphasis-tip"), "Emphasis (Ctrl+E)");
        assert_eq!(
            pt.t("template-protected"),
            "A aparência padrão não pode ser excluída."
        );
        assert_eq!(pt.t("template-keep-editing"), "Continuar editando");
        assert_eq!(pt.t("template-builtin-tag"), "padrão");
        assert_eq!(
            en.t("template-protected"),
            "The standard text look cannot be deleted."
        );
        assert_eq!(en.t("template-keep-editing"), "Keep editing");
        assert_eq!(
            pt.t_args(
                "template-preview-caption",
                &[
                    ("output", "Saída 1920×1080".into()),
                    (
                        "font",
                        pt.t_args("template-preview-font", &[("px", "90".into())])
                    ),
                ]
            ),
            "Saída 1920×1080 · fonte 90 px"
        );
    }

    #[test]
    fn obs_panel_uses_the_spec_wording() {
        let pt = Tr::new("pt-BR");
        assert_eq!(pt.t("obs"), "OBS");
        assert_eq!(pt.t("obs-tip"), "Link do OBS nesta rede");
        assert_eq!(pt.t("obs-generate"), "Gerar link do OBS");
        assert_eq!(pt.t("obs-new-link"), "Novo link");
        assert_eq!(pt.t("obs-off"), "O remoto está desligado.");
        assert_eq!(pt.t("obs-turn-on"), "Ligar o remoto");
        assert_eq!(pt.t("obs-copy"), "Copiar");
        assert_eq!(
            pt.t("obs-keep"),
            "O link atual continua valendo. Novo link mostra o endereço e encerra o anterior."
        );
        assert_eq!(
            pt.t("obs-hint"),
            "No OBS: Fontes → + → Navegador, cole o link, 1920×1080"
        );
        assert_eq!(pt.t("obs-lyrics"), "Letra");
        assert_eq!(pt.t("obs-media"), "Mídia");
        assert_eq!(pt.t("obs-connect"), "Ligar ao OBS");
        assert_eq!(pt.t("obs-host"), "Endereço");
        assert_eq!(pt.t("obs-port"), "Porta");
        assert_eq!(pt.t("obs-password"), "Senha");
        assert_eq!(
            pt.t("obs-password-note"),
            "Senha da rede local, guardada neste computador."
        );
        assert_eq!(
            pt.t("obs-ws-hint"),
            "No OBS: Ferramentas → Configurações do servidor WebSocket"
        );
        assert_eq!(pt.t("obs-status-off"), "Desligado");
        assert_eq!(pt.t("obs-status-connecting"), "Conectando…");
        assert_eq!(
            pt.t_args("obs-status-connected", &[("version", "33.0".into())]),
            "Conectado ao OBS 33.0"
        );
        assert_eq!(pt.t("obs-status-wrong-password"), "Senha errada");
        assert_eq!(pt.t("obs-status-not-found"), "Não encontrado");
        assert_eq!(pt.t("obs-status-timeout"), "Sem resposta");
        assert_eq!(pt.t("obs-media-input"), "Fonte de vídeo");
        assert_eq!(pt.t("obs-scene-during"), "Cena durante vídeo");
        assert_eq!(pt.t("obs-scene-after"), "Cena depois do vídeo");
        assert_eq!(pt.t("obs-scene-off"), "Desligada");
        assert_eq!(pt.t("obs-test"), "Testar");
        assert_eq!(
            pt.t_args("obs-source-missing", &[("name", "Patmos Vídeo".into())]),
            "Fonte não encontrada (Patmos Vídeo)"
        );

        let en = Tr::new("en");
        assert_eq!(en.t("obs"), "OBS");
        assert_eq!(en.t("obs-generate"), "Generate OBS link");
        assert_eq!(en.t("obs-new-link"), "New link");
        assert_eq!(en.t("obs-off"), "The remote is off.");
        assert_eq!(en.t("obs-turn-on"), "Turn the remote on");
        assert_eq!(en.t("obs-copy"), "Copy");
        assert_eq!(
            en.t("obs-keep"),
            "The current link still works. New link shows the address and stops the previous one."
        );
        assert_eq!(
            en.t("obs-hint"),
            "In OBS: Sources → + → Browser, paste the link, 1920×1080"
        );
        assert_eq!(en.t("obs-lyrics"), "Lyrics");
        assert_eq!(en.t("obs-media"), "Media");
        assert_eq!(en.t("obs-connect"), "Connect to OBS");
        assert_eq!(en.t("obs-host"), "Host");
        assert_eq!(en.t("obs-port"), "Port");
        assert_eq!(en.t("obs-password"), "Password");
        assert_eq!(
            en.t("obs-password-note"),
            "A password for the local network. It is stored on this computer."
        );
        assert_eq!(
            en.t("obs-ws-hint"),
            "In OBS: Tools → WebSocket Server Settings"
        );
        assert_eq!(en.t("obs-status-off"), "Off");
        assert_eq!(en.t("obs-status-connecting"), "Connecting…");
        assert_eq!(
            en.t_args("obs-status-connected", &[("version", "33.0".into())]),
            "Connected to OBS 33.0"
        );
        assert_eq!(en.t("obs-status-wrong-password"), "Wrong password");
        assert_eq!(en.t("obs-status-not-found"), "Not found");
        assert_eq!(en.t("obs-status-timeout"), "No answer");
        assert_eq!(en.t("obs-media-input"), "Video source");
        assert_eq!(en.t("obs-scene-during"), "Scene during video");
        assert_eq!(en.t("obs-scene-after"), "Scene after video");
        assert_eq!(en.t("obs-scene-off"), "Off");
        assert_eq!(en.t("obs-test"), "Test");
        assert_eq!(
            en.t_args("obs-source-missing", &[("name", "Patmos Vídeo".into())]),
            "Source not found (Patmos Vídeo)"
        );
    }

    /// One word for each thing (15-ux/15, GLOSSARY.md): a retired word fails here.
    #[test]
    fn retired_words_are_in_no_catalog_and_not_on_the_phone() {
        const PT_WORDS: &[&str] = &[
            "ao vivo",
            "publicar",
            "despublicar",
            "mostrar agora",
            "esconder tudo",
            "mostrar tudo",
            "modelo de letra",
            "modelos de letra",
            "playlist",
            "apagar",
            "remover",
            "aviso",
            "avisos",
            "encaixe do arquivo",
            "em fim do roteiro",
        ];
        const EN_WORDS: &[&str] = &[
            "live",
            "go live",
            "publish",
            "unpublish",
            "show now",
            "hide all",
            "lyric template",
            "lyric templates",
            "text model",
            "playlist",
        ];
        fn has(text: &str, word: &str) -> bool {
            let text = text.to_lowercase();
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphabetic());
            text.match_indices(word).any(|(at, _)| {
                edge(text[..at].chars().next_back()) && edge(text[at + word.len()..].chars().next())
            })
        }
        /// The words a catalog shows: no comments, ids or variables. The search synonyms
        /// (`find-words-*`) are what people type, not what Patmos says.
        fn shown(catalog: &str) -> String {
            let mut out = String::new();
            let mut synonyms = false;
            for line in catalog.lines().filter(|line| !line.starts_with('#')) {
                let value = if line.starts_with([' ', '}', '*', '[']) {
                    line
                } else {
                    synonyms = line.starts_with("find-words-");
                    line.split_once('=').map_or("", |(_, value)| value)
                };
                if synonyms {
                    continue;
                }
                // Drop `{ $name }` placeables, keep the text around them.
                let mut rest = value;
                while let Some(at) = rest.find('$') {
                    out.push_str(&rest[..at]);
                    let name = rest[at + 1..]
                        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
                        .map_or(rest.len(), |end| at + 1 + end);
                    rest = &rest[name..];
                }
                out.push_str(rest);
                out.push('\n');
            }
            out
        }
        /// The values of the phone's flat JSON catalog.
        fn values(json: &str) -> String {
            json.lines()
                .filter_map(|line| line.split_once(':'))
                .map(|(_, value)| format!("{value}\n"))
                .collect()
        }
        let phone = |name: &str| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../patmos-remote/web")
                .join(name);
            std::fs::read_to_string(path).expect("the phone's file")
        };
        let checks = [
            ("pt-BR.ftl", shown(PT_BR), PT_WORDS),
            ("en.ftl", shown(EN), EN_WORDS),
            ("pt-BR.json", values(&phone("i18n/pt-BR.json")), PT_WORDS),
            ("en.json", values(&phone("i18n/en.json")), EN_WORDS),
            // The page and its script carry Portuguese only as fallback text; in them
            // "live" is also a name in the code.
            ("index.html", phone("index.html"), PT_WORDS),
            ("app.js", phone("app.js"), PT_WORDS),
        ];
        let mut found = Vec::new();
        for (file, text, words) in checks {
            for word in words.iter().filter(|word| has(&text, word)) {
                found.push(format!("{file}: {word}"));
            }
        }
        assert!(found.is_empty(), "retired words: {found:?}");
    }
}
