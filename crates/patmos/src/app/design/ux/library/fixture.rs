//! What the library of the draft holds.

use patmos_kit::Icon;

use super::pictures::Picture::{self, Black, Land, Look};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Song,
    Image,
    Video,
    Fundo,
    Deck,
    Notice,
}

impl Kind {
    pub fn icon(self) -> Icon {
        match self {
            Self::Song => Icon::MusicNote,
            Self::Image => Icon::Image,
            Self::Video => Icon::FilmStrip,
            Self::Fundo => Icon::Waves,
            Self::Deck => Icon::Copy,
            Self::Notice => Icon::Megaphone,
        }
    }

    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Self::Song => ("Letra", "Lyrics"),
            Self::Image => ("Imagem", "Image"),
            Self::Video => ("Vídeo", "Video"),
            Self::Fundo => ("Fundo animado", "Moving background"),
            Self::Deck => ("Slides", "Slides"),
            Self::Notice => ("Anúncio", "Notice"),
        }
    }
}

/// The kinds a tab shows, in the order of the tabs. `None` is everything.
pub(super) const TABS: [(Option<Kind>, &str, &str); 7] = [
    (None, "Tudo", "All"),
    (Some(Kind::Song), "Letras", "Lyrics"),
    (Some(Kind::Image), "Imagens", "Images"),
    (Some(Kind::Video), "Vídeos", "Videos"),
    (Some(Kind::Fundo), "Fundos animados", "Moving"),
    (Some(Kind::Deck), "Slides", "Slides"),
    (Some(Kind::Notice), "Anúncios", "Notices"),
];

pub(super) type Words = (&'static str, &'static str);

pub(super) struct Item {
    pub kind: Kind,
    pub name: Words,
    /// A song's author.
    pub author: &'static str,
    pub picture: Picture,
    /// Two lines on the picture, for a song or a notice.
    pub lines: [Words; 2],
    /// A video's length, or how many pictures the slides have.
    pub mark: &'static str,
    pub in_run_order: bool,
    /// A line of the lyrics that holds "ceia" / "supper": before, the word, after.
    pub hit: Option<[Words; 3]>,
}

const NO_LINES: [Words; 2] = [("", ""), ("", "")];

const fn file(kind: Kind, name: Words, picture: Picture, mark: &'static str) -> Item {
    Item {
        kind,
        name,
        author: "",
        picture,
        lines: NO_LINES,
        mark,
        in_run_order: false,
        hit: None,
    }
}

const fn song(name: Words, author: &'static str, picture: Picture, lines: [Words; 2]) -> Item {
    Item {
        author,
        lines,
        ..file(Kind::Song, name, picture, "")
    }
}

const fn used(item: Item) -> Item {
    Item {
        in_run_order: true,
        ..item
    }
}

/// The song the draft has chosen.
pub(super) const CHOSEN_SONG: usize = 2;
pub(super) const CHOSEN_FUNDO: usize = 1;
pub(super) const CHOSEN_IMAGE: usize = 4;

/// Last used first.
pub(super) const ITEMS: [Item; 24] = [
    used(song(
        ("Grande é o Senhor", "Great is the Lord"),
        "Coral da Praça",
        Look("Envio · Aurora das águas"),
        [
            ("Canta, canta, toda a terra", "Sing, sing, all the earth"),
            ("um cântico de alegria", "lift a song of gladness"),
        ],
    )),
    file(
        Kind::Fundo,
        ("Aurora da noite", "Night aurora"),
        Look("Aurora azul profunda"),
        "",
    ),
    song(
        ("Luz na escada", "Light on the stairs"),
        "Vozes do Morro",
        Look("Aurora azul profunda"),
        [
            ("O vento abre a porta", "The wind opens the door"),
            ("a casa fica em paz", "the house is at peace"),
        ],
    ),
    used(file(Kind::Video, ("Recado", "Message"), Land(0), "0:32")),
    file(Kind::Image, ("Mesa da ceia", "Supper table"), Land(1), ""),
    file(
        Kind::Fundo,
        ("Ondas do mar", "Sea waves"),
        Look("Ondas do mar"),
        "",
    ),
    file(
        Kind::Deck,
        ("Ceia: a ordem", "Supper: the order"),
        Land(1),
        "6",
    ),
    Item {
        hit: Some([
            ("Na ", "At "),
            ("ceia", "supper"),
            (" ele deu graças", " he gave thanks"),
        ]),
        ..song(
            ("Pão e vinho", "Bread and wine"),
            "Voz e Violão",
            Look("Envio · Brasas quentes"),
            [
                ("Pão e vinho", "Bread and wine"),
                ("vida e perdão", "life and pardon"),
            ],
        )
    },
    file(
        Kind::Notice,
        ("Ceia neste domingo, às 19h", "Supper this Sunday, 7 pm"),
        Black,
        "",
    ),
    file(
        Kind::Image,
        ("Aurora da noite (imagem)", "Night aurora (image)"),
        Look("Aurora azul profunda"),
        "",
    ),
    file(
        Kind::Fundo,
        ("Raios dourados", "Golden rays"),
        Look("Raios dourados"),
        "",
    ),
    song(
        ("Ceia do Rei", "The King's supper"),
        "Coral da Praça",
        Black,
        [
            ("Vem à ceia do Rei", "Come to the King's supper"),
            ("vem, há lugar", "come, there is room"),
        ],
    ),
    used(file(Kind::Deck, ("Fotos", "Photos"), Land(2), "12")),
    file(
        Kind::Fundo,
        ("Vitral de catedral", "Cathedral glass"),
        Look("Vitral de catedral"),
        "",
    ),
    song(
        ("Mesa do meio-dia", "Midday table"),
        "Coral da Praça",
        Land(2),
        [
            ("O sol no alto", "The sun is high"),
            ("o pão na mão", "the bread in hand"),
        ],
    ),
    file(Kind::Image, ("Campo", "Field"), Land(2), ""),
    file(
        Kind::Video,
        ("Raios dourados (vídeo)", "Golden rays (video)"),
        Look("Raios dourados"),
        "0:20",
    ),
    song(
        ("Porta sem chave", "Door without a key"),
        "Duo da Janela",
        Black,
        [
            ("Bati e já era aberta", "I knocked, it was open"),
            ("a porta do lar", "the door of the home"),
        ],
    ),
    file(
        Kind::Fundo,
        ("Seda real", "Royal silk"),
        Look("Seda real"),
        "",
    ),
    file(Kind::Image, ("Lago", "Lake"), Land(3), ""),
    file(
        Kind::Notice,
        ("Carro com o farol aceso", "Car with its lights on"),
        Black,
        "",
    ),
    song(
        ("Janela alta", "High window"),
        "Quarteto da Serra",
        Look("Nuvens douradas"),
        [
            ("Da janela alta", "From the high window"),
            ("vejo o dia vir", "I see the day come"),
        ],
    ),
    file(
        Kind::Fundo,
        ("Constelação azul", "Blue constellation"),
        Look("Constelação azul"),
        "",
    ),
    file(
        Kind::Fundo,
        ("Nebulosa oceânica", "Ocean nebula"),
        Look("Nebulosa oceânica"),
        "",
    ),
];

/// The slides of the chosen song: the section, then its lines.
pub(super) const SLIDES: [(Words, [Words; 2]); 6] = [
    (
        ("Verso 1", "Verse 1"),
        [
            ("O vento abre a porta", "The wind opens the door"),
            ("a casa fica em paz", "the house is at peace"),
        ],
    ),
    (
        ("Refrão", "Chorus"),
        [
            ("Canta, casa, canta", "Sing, house, sing"),
            ("há pão na mesa", "there is bread on the table"),
        ],
    ),
    (
        ("Verso 2", "Verse 2"),
        [
            ("Degrau por degrau", "Step after step"),
            ("a noite se desfaz", "the night comes undone"),
        ],
    ),
    (
        ("Refrão", "Chorus"),
        [
            ("Canta, casa, canta", "Sing, house, sing"),
            ("há pão na mesa", "there is bread on the table"),
        ],
    ),
    (
        ("Ponte", "Bridge"),
        [
            ("Luz que não se apaga", "Light that never fades"),
            ("luz que me refaz", "light that makes me new"),
        ],
    ),
    (
        ("Refrão", "Chorus"),
        [
            ("Canta, casa, canta", "Sing, house, sing"),
            ("há pão na mesa", "there is bread on the table"),
        ],
    ),
];
