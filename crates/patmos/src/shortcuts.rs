//! Every shortcut, one line each. The shortcuts page draws these lines, and a test in
//! `app/keys.rs` holds them against the keys the app answers.

use eframe::egui;

/// A column of the shortcuts page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    Slides,
    Screen,
    Find,
    Build,
}

/// One line of the shortcuts page.
pub(crate) struct Shortcut {
    pub group: Group,
    /// The key caps. `{cmd}` is Ctrl or ⌘, `{space}` the space bar's name.
    pub caps: &'static [&'static str],
    /// What it does with slides live and with a video live: a message id, or nothing.
    pub song: Option<&'static str>,
    pub video: Option<&'static str>,
    /// The plain keys of the line that the key handling (`app/keys.rs`) answer. A test
    /// holds the two together; chords and the keys of one view have none here.
    #[cfg_attr(not(test), allow(dead_code))]
    pub keys: &'static [egui::Key],
}

const fn both(
    group: Group,
    caps: &'static [&'static str],
    what: &'static str,
    keys: &'static [egui::Key],
) -> Shortcut {
    Shortcut {
        group,
        caps,
        song: Some(what),
        video: Some(what),
        keys,
    }
}

const fn song_only(
    group: Group,
    caps: &'static [&'static str],
    what: &'static str,
    keys: &'static [egui::Key],
) -> Shortcut {
    Shortcut {
        group,
        caps,
        song: Some(what),
        video: None,
        keys,
    }
}

const fn video_only(
    group: Group,
    caps: &'static [&'static str],
    what: &'static str,
    keys: &'static [egui::Key],
) -> Shortcut {
    Shortcut {
        group,
        caps,
        song: None,
        video: Some(what),
        keys,
    }
}

/// Every shortcut the shortcuts page shows.
pub(crate) const SHORTCUTS: &[Shortcut] = {
    use Group::{Build, Find, Screen, Slides};
    use egui::Key as K;
    &[
        song_only(
            Slides,
            &["→", "{space}", "Page Down"],
            "sc-next",
            &[K::ArrowRight, K::Space, K::PageDown],
        ),
        song_only(
            Slides,
            &["←", "Page Up"],
            "sc-previous",
            &[K::ArrowLeft, K::PageUp],
        ),
        song_only(Slides, &["Alt ↓", "Alt ↑"], "sc-step", &[]),
        song_only(
            Slides,
            &["1 – 9"],
            "sc-section",
            &[
                K::Num1,
                K::Num2,
                K::Num3,
                K::Num4,
                K::Num5,
                K::Num6,
                K::Num7,
                K::Num8,
                K::Num9,
            ],
        ),
        video_only(Slides, &["{space}"], "sc-play", &[K::Space]),
        video_only(Slides, &["Home"], "sc-restart", &[K::Home]),
        video_only(
            Slides,
            &["←", "→"],
            "sc-seek",
            &[K::ArrowLeft, K::ArrowRight],
        ),
        both(Slides, &["Enter"], "sc-enter", &[K::Enter]),
        both(Slides, &["{cmd} ←", "{cmd} →"], "sc-item", &[]),
        both(
            Screen,
            &["B", ".", "F3"],
            "sc-black",
            &[K::B, K::Period, K::F3],
        ),
        song_only(Screen, &["T", "F2"], "sc-text", &[K::T, K::F2]),
        song_only(Screen, &["G", "F4"], "sc-background", &[K::G, K::F4]),
        both(Screen, &["F5"], "sc-freeze", &[K::F5]),
        both(Screen, &["F6"], "sc-announce", &[K::F6]),
        both(Screen, &["F7"], "sc-projection", &[K::F7]),
        both(Screen, &["F8"], "sc-reset", &[K::F8]),
        both(Find, &["{cmd} F"], "sc-find", &[]),
        song_only(Find, &["{cmd} Shift F"], "sc-find-slides", &[]),
        both(Find, &["F1"], "sc-shortcuts", &[K::F1]),
        both(Find, &["Esc"], "sc-escape", &[]),
        both(Build, &["{cmd} Z"], "sc-undo", &[]),
        both(Build, &["{cmd} A"], "sc-select-all", &[]),
        both(Build, &["Delete"], "sc-remove", &[]),
        both(Build, &["{cmd} ↑", "{cmd} ↓"], "sc-move", &[]),
    ]
};
