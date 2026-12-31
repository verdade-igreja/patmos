//! The two searches of ticket 79 as built, on the words of the draft `ux-search`.

use eframe::egui;
use patmos_kit::Icon;

use super::super::Screen;
use super::super::today_panels::{Over, paint, topic, with_live};
use super::pen::FRAMES;
use crate::app::view::{self, Busy, Floating, LibraryRow, RunLibrary};
use crate::i18n::Tr;

pub(in crate::app::design) const SCREEN: Screen = Screen {
    name: "ux-search-built",
    states: &[
        "library-all",
        "library-songs",
        "global-empty",
        "global-results",
        "global-fundo",
    ],
    frames: FRAMES,
    draw,
};

fn draw(ui: &mut egui::Ui, state: &str, lang: &str) {
    let tr = Tr::new(lang);
    match state {
        "library-all" => library(ui, &tr, true, lang),
        "library-songs" => library(ui, &tr, false, lang),
        "global-fundo" => global(ui, &tr, false, true, lang),
        other => global(ui, &tr, other == "global-empty", false, lang),
    }
}

fn library(ui: &mut egui::Ui, tr: &Tr, all: bool, lang: &str) {
    let en = lang == "en";
    let songs = super::search::songs(lang);
    let mut names: Vec<(&str, &str)> = songs.iter().map(|hit| (hit.name, hit.note)).collect();
    if all {
        names.truncate(3);
        names.extend(if en {
            [
                ("Supper: the order", "6 images"),
                ("supper-table.jpg", ""),
                ("supper-bread.jpg", ""),
                ("supper-hall.mp4", "0:42"),
                ("Supper this Sunday, 7 pm", "Top · Still · 30 s"),
            ]
        } else {
            [
                ("Ceia: a ordem", "6 imagens"),
                ("ceia-mesa.jpg", ""),
                ("ceia-pao.jpg", ""),
                ("ceia-salao.mp4", "0:42"),
                ("Ceia neste domingo, às 19h", "Em cima · Parado · 30 s"),
            ]
        });
    }
    let rows: Vec<LibraryRow<'_>> = names
        .iter()
        .enumerate()
        .map(|(index, (title, detail))| LibraryRow {
            kind: match index {
                0..3 => RunLibrary::Songs,
                3 => RunLibrary::Slides,
                7 => RunLibrary::Announcements,
                _ => RunLibrary::Media,
            },
            slide: title,
            key: index as i64,
            title,
            detail,
            found: None,
            tags: &[],
            on: index == 0,
            in_run: index == 1,
            swatch: None,
            behind: None,
            pixels: None,
            lists: &[],
            file: false,
            live: false,
        })
        .collect();
    let targets = [if en { "Singing" } else { "Louvor" }.to_owned()];
    let kind = if all {
        RunLibrary::All
    } else {
        RunLibrary::Songs
    };
    let hint = tr.t(if all {
        "lib-hint-all"
    } else {
        "lib-hint-songs"
    });
    let state = view::LibraryState {
        worn: &[],
        reveal: None,
        select_search: false,
        found: Some([11, 4, 2, 1, 0, 1, 1]),
        kind,
        targets: &targets,
        target: Some(0),
        search: if en { "supper" } else { "ceia" },
        rows: &rows,
        playlists: &[],
        counts: &[],
        total: 0,
        collection: None,
        filter: 0,
        by_name: false,
        as_list: false,
        only: None,
        can_undo: None,
        chosen: Some(0),
        naming: None,
        marked: 1,
        locked: false,
        empty: "",
        action: None,
        fundo_action: None,
        playing: None,
        video_percent: None,
        links: &[],
        focus_search: true,
        preview: None,
        hint: &hint,
        plain: true,
        announce: None,
    };
    let at = if all {
        view::Topic::Library
    } else {
        view::Topic::Songs
    };
    with_live(tr, |base| {
        paint(
            ui,
            tr,
            base,
            Busy::None,
            topic(at),
            Over {
                library: Some(state),
                ..Over::default()
            },
        );
    });
}

fn global(ui: &mut egui::Ui, tr: &Tr, empty: bool, fundo: bool, lang: &str) {
    let row = |icon: Icon, name: &str, note: &str, kind: &str| view::FindAnyRow {
        icon,
        name: name.to_owned(),
        note: note.to_owned(),
        kind: tr.t(kind),
    };
    let en = lang == "en";
    let say = |pt: &'static str, other: &'static str| if en { other } else { pt };
    let song = row(
        Icon::MusicNote,
        say("Ceia do Rei", "Supper hymn"),
        say("Coral da Praça", "Choir of the Square"),
        "find-any-song",
    );
    let rows = if empty {
        vec![
            song,
            row(
                Icon::List,
                say("Culto de quarta", "Wednesday service"),
                say("23/12", "12/23"),
                "find-any-run",
            ),
            row(
                Icon::Copy,
                say("Avisos da semana", "Notices of the week"),
                say("4 imagens", "4 images"),
                "lib-tab-slides",
            ),
        ]
    } else {
        vec![
            song,
            row(
                Icon::Copy,
                say("Ceia: a ordem", "Supper: the order"),
                say("6 imagens · no roteiro", "6 images · in the run order"),
                "lib-tab-slides",
            ),
            row(
                Icon::Image,
                say("ceia-mesa.jpg", "supper-table.jpg"),
                say("Imagem", "Image"),
                "lib-tab-media",
            ),
            row(
                Icon::List,
                say("Culto de ceia", "Supper service"),
                say("06/12", "12/06"),
                "find-any-run",
            ),
            row(
                Icon::Plus,
                say("Nova música \"ceia\"", "New song \"supper\""),
                &tr.t("find-any-new-song-note"),
                "find-any-create",
            ),
        ]
    };
    let azul = [
        row(
            Icon::Image,
            say("Montanha azul", "Blue mountain"),
            &tr.t("find-any-image"),
            "find-any-fundo",
        ),
        row(
            Icon::Play,
            say("Raios de luz", "Rays of light"),
            &tr.t("floating-plugins"),
            "find-any-fundo",
        ),
        row(
            Icon::Gear,
            &tr.t("sound-device"),
            &tr.t("floating-sound"),
            "find-any-setting",
        ),
    ];
    with_live(tr, |base| {
        // Shortened, so it can borrow the rows of this screen.
        let mut base = base;
        base.find_any = Some(view::FindAnyState {
            text: match (empty, fundo) {
                (true, _) => "",
                (_, true) => say("azul", "blue"),
                _ => say("ceia", "supper"),
            },
            rows: if fundo { &azul } else { &rows },
            chosen: 0,
            recent: empty,
            can_add: true,
            uses: fundo,
            can_show: fundo,
            reveal: false,
            select: false,
        });
        paint(
            ui,
            tr,
            base,
            Busy::None,
            Floating::default(),
            Over::default(),
        );
    });
}
