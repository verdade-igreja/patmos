//! Which language the app speaks.

/// The library setting that keeps the chosen language.
pub(crate) const KEY: &str = "ui_lang";

/// `--lang` wins for this run. Then the stored choice. A library used before this setting
/// existed stays in Portuguese. A new one follows the system, Portuguese when it is neither.
pub(crate) fn choose(
    flag: Option<&str>,
    stored: Option<&str>,
    used_before: bool,
    system: Option<&str>,
) -> &'static str {
    if let Some(lang) = flag.or(stored).and_then(known) {
        return lang;
    }
    if used_before {
        return "pt-BR";
    }
    from_system(system)
}

/// The language for a system locale such as `en-US` or `pt_BR.UTF-8`.
pub(crate) fn from_system(system: Option<&str>) -> &'static str {
    match system {
        Some(tag) if tag.to_ascii_lowercase().starts_with("en") => "en",
        _ => "pt-BR",
    }
}

fn known(lang: &str) -> Option<&'static str> {
    ["pt-BR", "en"].into_iter().find(|known| *known == lang)
}

#[cfg(test)]
mod tests {
    use super::choose;

    #[test]
    fn the_first_start_follows_the_system() {
        assert_eq!(choose(None, None, false, Some("en-US")), "en");
        assert_eq!(choose(None, None, false, Some("pt_PT.UTF-8")), "pt-BR");
        assert_eq!(choose(None, None, false, Some("de-DE")), "pt-BR");
        assert_eq!(choose(None, None, false, None), "pt-BR");
    }

    #[test]
    fn the_stored_choice_wins_over_the_system() {
        assert_eq!(choose(None, Some("en"), true, Some("pt-BR")), "en");
        assert_eq!(choose(None, Some("pt-BR"), false, Some("en-US")), "pt-BR");
    }

    #[test]
    fn the_flag_wins_over_the_stored_choice() {
        assert_eq!(choose(Some("en"), Some("pt-BR"), true, None), "en");
        assert_eq!(choose(Some("pt-BR"), Some("en"), true, None), "pt-BR");
    }

    #[test]
    fn a_library_from_before_the_setting_stays_in_portuguese() {
        assert_eq!(choose(None, None, true, Some("en-US")), "pt-BR");
    }
}
