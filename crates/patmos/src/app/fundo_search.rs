//! Name match for the Fundos panel and for "Modelos…". Colour match joins this
//! module in ticket 08.

/// True when `name` contains `query` after folding case, accents and spacing.
/// An empty query, or one that folds to nothing, matches every name.
/// Ticket 08 adds a colour match beside this; a name match always counts.
pub fn name_matches(name: &str, query: &str) -> bool {
    let query = patmos_library::normalise(query);
    query.is_empty() || patmos_library::normalise(name).contains(&query)
}

#[cfg(test)]
mod tests {
    use super::name_matches;

    #[test]
    fn graca_finds_graca_with_the_cedilla() {
        assert!(name_matches("Graça", "graca"));
        assert!(name_matches("Graça.png", "graca"));
    }

    #[test]
    fn a_query_that_is_not_in_the_name_misses() {
        assert!(!name_matches("Graça", "xyzzy"));
        assert!(!name_matches("Céu azul", "verde"));
    }

    #[test]
    fn an_empty_query_matches_every_name() {
        assert!(name_matches("Graça", ""));
        assert!(name_matches("Graça", "   "));
    }

    #[test]
    fn case_and_accents_are_ignored() {
        assert!(name_matches("Céu azul", "CEU"));
        assert!(name_matches("Blue sky", "blue"));
    }
}
