//! The saved looks. Putting a recipe on the projector remembers it once.
//!
//! Identity is [`fingerprint`]: the same picture is one entry, whether it was saved by
//! name or remembered because it went live.

use serde::{Deserialize, Serialize};

use crate::looks::{LOOKS, Look};
use crate::recipe::{Recipe, fingerprint};

/// The six looks every book from v0.9.0 had. A file without a given-looks record is
/// treated as having been given these, even if the operator later deleted one.
const ORIGINAL_LOOKS: [&str; 6] = ["aurora", "clouds", "rays", "mesh", "silk", "embers"];

/// One saved look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    pub name: String,
    pub favorite: bool,
    pub recipe: Recipe,
}

/// The live picture, the picture being designed, and every look that was kept.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Book {
    live: Recipe,
    draft: Recipe,
    draft_name: String,
    entries: Vec<Entry>,
    next_id: u64,
    /// The saved entry that is on the projector. Old books omit it; [`Book::repaired`]
    /// fills it from the live picture once.
    #[serde(default)]
    live_entry: Option<u64>,
    /// `LOOKS` ids this book has already been given. A missing one is added once.
    #[serde(default)]
    given_looks: Vec<String>,
}

impl Book {
    /// The six lyric looks, with `live_index` on the projector and in the draft.
    pub fn seeded(live_index: usize) -> Self {
        let mut book = Self {
            live: Recipe::default(),
            draft: Recipe::default(),
            draft_name: String::new(),
            entries: Vec::new(),
            next_id: 1,
            live_entry: None,
            given_looks: Vec::new(),
        };
        for look in LOOKS.iter() {
            book.given_looks.push(look.id.to_owned());
            let id = book.next_id;
            book.next_id += 1;
            book.entries.push(Entry {
                id,
                name: format!("look:{}", look.id),
                favorite: false,
                recipe: look.recipe.clone().sanitized(),
            });
        }
        let index = live_index.min(book.entries.len().saturating_sub(1));
        if let Some(entry) = book.entries.get(index) {
            book.live = entry.recipe.clone();
            book.draft = entry.recipe.clone();
            book.draft_name = entry.name.clone();
            book.live_entry = Some(entry.id);
        }
        book
    }

    /// The id `seeded` selects for `live_index`.
    pub fn seed_id(live_index: usize) -> u64 {
        live_index.min(LOOKS.len().saturating_sub(1)) as u64 + 1
    }

    pub fn live(&self) -> &Recipe {
        &self.live
    }

    pub fn draft(&self) -> &Recipe {
        &self.draft
    }

    pub fn draft_mut(&mut self) -> &mut Recipe {
        &mut self.draft
    }

    pub fn draft_name(&self) -> &str {
        &self.draft_name
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn entry(&self, id: u64) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Repair a book read from an older file: ids stay unique, recipes stay in range.
    pub fn repaired(mut self) -> Self {
        self.live = self.live.sanitized();
        self.draft = self.draft.sanitized();
        let mut next = 1_u64;
        for entry in &mut self.entries {
            entry.recipe = entry.recipe.clone().sanitized();
            if entry.id == 0 {
                entry.id = next;
            }
            next = next.max(entry.id.saturating_add(1));
        }
        self.next_id = self.next_id.max(next);
        self.restore_given_looks();
        self.restore_live_entry();
        self
    }

    /// An old book has no live entry id: find it from the picture once.
    fn restore_live_entry(&mut self) {
        if self
            .live_entry
            .is_some_and(|id| self.entries.iter().any(|entry| entry.id == id))
        {
            return;
        }
        let print = fingerprint(&self.live);
        self.live_entry = self
            .entries
            .iter()
            .find(|entry| fingerprint(&entry.recipe) == print)
            .map(|entry| entry.id);
    }

    /// Give this book every look in [`LOOKS`] it has not been given yet.
    fn restore_given_looks(&mut self) {
        if self.given_looks.is_empty() {
            self.given_looks = ORIGINAL_LOOKS.iter().map(|id| (*id).to_owned()).collect();
        }
        for look in LOOKS.iter() {
            if self.given_looks.iter().any(|id| id == look.id) {
                continue;
            }
            if !self.has_picture(&look.recipe) {
                self.add_stock_look(look);
            }
            self.given_looks.push(look.id.to_owned());
        }
    }

    fn has_picture(&self, recipe: &Recipe) -> bool {
        let print = fingerprint(recipe);
        self.entries
            .iter()
            .any(|entry| fingerprint(&entry.recipe) == print)
    }

    fn add_stock_look(&mut self, look: &Look) {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.entries.push(Entry {
            id,
            name: format!("look:{}", look.id),
            favorite: false,
            recipe: look.recipe.clone().sanitized(),
        });
    }

    /// Copy `id` into the draft. The live picture is left as it is.
    pub fn load_draft(&mut self, id: u64) -> bool {
        let Some(entry) = self.entry(id).cloned() else {
            return false;
        };
        self.draft = entry.recipe;
        self.draft_name = entry.name;
        true
    }

    pub fn toggle_favorite(&mut self, id: u64) -> Option<bool> {
        let entry = self.entries.iter_mut().find(|entry| entry.id == id)?;
        entry.favorite = !entry.favorite;
        Some(entry.favorite)
    }

    /// Where `id` stands in the book, with the entry: what [`Self::restore`] needs back.
    pub fn position(&self, id: u64) -> Option<(usize, Entry)> {
        let at = self.entries.iter().position(|entry| entry.id == id)?;
        Some((at, self.entries[at].clone()))
    }

    /// Puts a removed entry back where it stood. Refused when its picture was kept again.
    pub fn restore(&mut self, at: usize, entry: Entry) -> bool {
        let print = fingerprint(&entry.recipe);
        if self
            .entries
            .iter()
            .any(|other| other.id == entry.id || fingerprint(&other.recipe) == print)
        {
            return false;
        }
        self.entries.insert(at.min(self.entries.len()), entry);
        true
    }

    /// Renames a saved look. A stock look keeps its name, and an empty name is refused.
    pub fn rename(&mut self, id: u64, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.is_stock(id) {
            return false;
        }
        let drafted = fingerprint(&self.draft);
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) else {
            return false;
        };
        entry.name = name.to_owned();
        if fingerprint(&entry.recipe) == drafted {
            self.draft_name = entry.name.clone();
        }
        true
    }

    /// Keep the draft under `name` without putting it on the projector.
    ///
    /// An empty `name` leaves an existing entry's name, and names a new one.
    pub fn save_named(&mut self, name: &str) -> u64 {
        self.draft = self.draft.clone().sanitized();
        let draft = self.draft.clone();
        let id = self.remember(&draft, name);
        self.copy_entry_into_draft(id);
        id
    }

    /// A stock look: its picture is one of [`LOOKS`], which "Salvar" never changes.
    pub fn is_stock(&self, id: u64) -> bool {
        let Some(entry) = self.entry(id) else {
            return false;
        };
        let print = fingerprint(&entry.recipe);
        LOOKS.iter().any(|look| fingerprint(&look.recipe) == print)
    }

    /// "Salvar como novo": keep the draft as a new entry. A taken name gets " 2", " 3"…
    ///
    /// A picture the book already holds is not added twice: its id comes back unchanged.
    pub fn save_as_new(&mut self, name: &str) -> u64 {
        self.draft = self.draft.clone().sanitized();
        let print = fingerprint(&self.draft);
        if let Some(entry) = self
            .entries
            .iter()
            .find(|entry| fingerprint(&entry.recipe) == print)
        {
            let id = entry.id;
            self.copy_entry_into_draft(id);
            return id;
        }
        let name = self.free_name(name.trim());
        let draft = self.draft.clone();
        let id = self.remember(&draft, &name);
        self.copy_entry_into_draft(id);
        id
    }

    /// "Salvar": the draft replaces `id`'s picture and keeps its favourite; a non-empty `name`
    /// renames it. Stock looks, unknown ids and a picture another entry holds are refused.
    pub fn overwrite(&mut self, id: u64, name: &str) -> bool {
        if self.is_stock(id) {
            return false;
        }
        let recipe = self.draft.clone().sanitized();
        let print = fingerprint(&recipe);
        if self
            .entries
            .iter()
            .any(|entry| entry.id != id && fingerprint(&entry.recipe) == print)
        {
            return false;
        }
        let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) else {
            return false;
        };
        entry.recipe = recipe.clone();
        if !name.trim().is_empty() {
            entry.name = name.trim().to_owned();
        }
        self.draft = recipe;
        self.draft_name = entry.name.clone();
        true
    }

    /// `name`, or `name 2`, `name 3`… so no two entries share it. Empty stays empty.
    fn free_name(&self, name: &str) -> String {
        if name.is_empty() {
            return String::new();
        }
        let taken = |candidate: &str| self.entries.iter().any(|entry| entry.name == candidate);
        if !taken(name) {
            return name.to_owned();
        }
        (2..)
            .map(|n| format!("{name} {n}"))
            .find(|candidate| !taken(candidate))
            .unwrap_or_default()
    }

    /// The draft becomes the live picture, and is remembered if it is new.
    pub fn put_live(&mut self, name: &str) -> u64 {
        self.draft = self.draft.clone().sanitized();
        self.live = self.draft.clone();
        let live = self.live.clone();
        let id = self.remember(&live, name);
        self.copy_entry_into_draft(id);
        self.live = self.draft.clone();
        self.live_entry = Some(id);
        id
    }

    /// Forget `id`. The look on the projector cannot be removed; ids are never reused.
    pub fn remove(&mut self, id: u64) -> bool {
        let Some(index) = self.entries.iter().position(|entry| entry.id == id) else {
            return false;
        };
        if self.live_id() == Some(id) {
            return false;
        }
        self.entries.remove(index);
        true
    }

    /// The saved entry that is on the projector. After Salvar its picture may differ
    /// from [`Self::live`] until "Usar agora".
    pub fn live_id(&self) -> Option<u64> {
        self.live_entry
            .filter(|id| self.entries.iter().any(|entry| entry.id == *id))
    }

    /// A fresh draft: the default recipe, no name. The projector keeps its picture.
    pub fn new_draft(&mut self) {
        self.draft = Recipe::default();
        self.draft_name = String::new();
    }

    /// A draft that starts as the saved look `id`, with no name: saving it leaves `id` alone.
    pub fn vary(&mut self, id: u64) -> bool {
        let Some(recipe) = self.entry(id).map(|entry| entry.recipe.clone()) else {
            return false;
        };
        self.draft = recipe;
        self.draft_name = String::new();
        true
    }

    fn copy_entry_into_draft(&mut self, id: u64) {
        let Some((name, recipe)) = self
            .entry(id)
            .map(|entry| (entry.name.clone(), entry.recipe.clone()))
        else {
            return;
        };
        self.draft_name = name;
        self.draft = recipe;
    }

    /// Remember `recipe` once. The same picture updates its name instead of adding a row.
    pub fn remember(&mut self, recipe: &Recipe, name: &str) -> u64 {
        let recipe = recipe.clone().sanitized();
        let print = fingerprint(&recipe);
        let name = name.trim();
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| fingerprint(&entry.recipe) == print)
        {
            if !name.is_empty() {
                entry.name = name.to_owned();
            }
            return entry.id;
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let name = if name.is_empty() {
            stock_name(&recipe).unwrap_or_else(|| format!("recipe:{id}"))
        } else {
            name.to_owned()
        };
        self.entries.push(Entry {
            id,
            name,
            favorite: false,
            recipe,
        });
        id
    }
}

fn stock_name(recipe: &Recipe) -> Option<String> {
    let print = fingerprint(recipe);
    LOOKS
        .iter()
        .find(|look| fingerprint(&look.recipe) == print)
        .map(|look| format!("look:{}", look.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Family;
    use crate::recipe::family_of;

    #[test]
    fn saving_as_new_adds_one_entry_and_never_reuses_a_name() {
        let mut book = Book::seeded(0);
        let before = book.entries().len();
        book.draft_mut().brightness = 0.31;
        let first = book.save_as_new("Noite");
        assert_eq!(book.entries().len(), before + 1);
        assert_eq!(book.entry(first).unwrap().name, "Noite");
        book.draft_mut().brightness = 0.42;
        let second = book.save_as_new("Noite");
        assert_ne!(first, second);
        assert_eq!(book.entry(second).unwrap().name, "Noite 2");
        assert_eq!(book.entries().len(), before + 2);
        // The same picture again is not a third row.
        assert_eq!(book.save_as_new("Outra"), second);
        assert_eq!(book.entries().len(), before + 2);
    }

    #[test]
    fn overwriting_changes_only_that_entry_and_never_a_stock_look() {
        let mut book = Book::seeded(0);
        book.draft_mut().brightness = 0.33;
        let mine = book.save_as_new("Minha");
        let others: Vec<Entry> = book
            .entries()
            .iter()
            .filter(|entry| entry.id != mine)
            .cloned()
            .collect();
        book.draft_mut().brightness = 0.77;
        assert!(book.overwrite(mine, ""));
        let entry = book.entry(mine).unwrap();
        assert!((entry.recipe.brightness - 0.77).abs() < 1e-6);
        assert_eq!(entry.name, "Minha");
        for other in &others {
            assert_eq!(book.entry(other.id), Some(other));
        }
        let stock = book.entries()[1].clone();
        assert!(book.is_stock(stock.id));
        assert!(!book.is_stock(mine));
        assert!(book.load_draft(stock.id));
        book.draft_mut().brightness = 0.12;
        assert!(!book.overwrite(stock.id, "Nova"));
        assert_eq!(book.entry(stock.id), Some(&stock));
        assert!(!book.overwrite(999, ""));
        book.draft_mut().brightness = 0.61;
        assert!(book.overwrite(mine, "Renomeada"));
        assert_eq!(book.entry(mine).unwrap().name, "Renomeada");
    }

    #[test]
    fn designing_does_not_change_what_is_live_and_using_it_remembers_it_once() {
        let mut book = Book::seeded(0);
        let live = book.live().clone();
        let before = book.entries().len();
        book.draft_mut().brightness = 0.15;
        assert_eq!(book.live(), &live);
        book.put_live("");
        assert!((book.live().brightness - 0.15).abs() < 1e-6);
        assert_eq!(book.entries().len(), before + 1);
        let id = book.entries().last().unwrap().id;
        book.put_live("");
        assert_eq!(book.entries().len(), before + 1);
        assert_eq!(book.entries().last().unwrap().id, id);
    }

    #[test]
    fn saving_names_the_draft_and_leaves_the_projector() {
        let mut book = Book::seeded(2);
        let live = book.live().clone();
        book.draft_mut().brightness = 0.2;
        let id = book.save_named("  Evening  ");
        assert_eq!(book.entry(id).unwrap().name, "Evening");
        assert_eq!(book.live(), &live);
        assert!((book.draft().brightness - 0.2).abs() < 1e-6);
    }

    #[test]
    fn loading_a_saved_look_fills_the_draft_only() {
        let mut book = Book::seeded(0);
        let live = book.live().clone();
        let other = book.entries()[3].id;
        assert!(book.load_draft(other));
        assert_eq!(book.draft(), &book.entry(other).unwrap().recipe);
        assert_eq!(book.live(), &live);
        assert!(!book.load_draft(999));
    }

    #[test]
    fn removing_forgets_a_look_refuses_the_live_one_and_never_reuses_its_id() {
        let mut book = Book::seeded(0);
        let live = book.live_id().expect("live entry");
        assert!(!book.remove(live), "the live look stays");
        let other = book.entries()[3].id;
        let before = book.entries().len();
        assert!(book.remove(other));
        assert!(book.entry(other).is_none());
        assert_eq!(book.entries().len(), before - 1);
        assert!(!book.remove(other), "already gone");
        book.draft_mut().brightness = 0.11;
        let id = book.save_named("New");
        assert!(id > other && id as usize > before, "a fresh id");
    }

    #[test]
    fn a_favorite_toggles_and_the_stock_looks_split_by_colour() {
        let mut book = Book::seeded(0);
        let id = book.entries()[0].id;
        assert_eq!(book.toggle_favorite(id), Some(true));
        assert_eq!(book.toggle_favorite(id), Some(false));
        assert_eq!(book.toggle_favorite(999), None);
        let gold = book
            .entries()
            .iter()
            .filter(|entry| family_of(&entry.recipe) == Family::Gold)
            .count();
        let blue = book
            .entries()
            .iter()
            .filter(|entry| family_of(&entry.recipe) == Family::Blue)
            .count();
        assert_eq!(gold, 3, "rays, embers and dawn");
        assert_eq!(blue, 5, "the cool looks and aurora with stars");
    }

    fn user_recipe(brightness: f32) -> Recipe {
        let mut recipe = LOOKS[0].recipe.clone();
        recipe.brightness = brightness;
        recipe.sanitized()
    }

    fn look_named(book: &Book, name: &str) -> Entry {
        book.entries()
            .iter()
            .find(|entry| entry.name == name)
            .cloned()
            .unwrap_or_else(|| panic!("{name}"))
    }

    /// A book as v0.9.0–v0.10.2 stored it: six stock looks, then the user's own 7 and 8.
    fn six_look_book_json() -> String {
        let mut entries = Vec::new();
        for (index, look) in LOOKS.iter().take(6).enumerate() {
            entries.push(serde_json::json!({
                "id": index as u64 + 1,
                "name": format!("look:{}", look.id),
                "favorite": look.id == "silk",
                "recipe": look.recipe.clone().sanitized(),
            }));
        }
        entries.push(serde_json::json!({
            "id": 7,
            "name": "Minha",
            "favorite": true,
            "recipe": user_recipe(0.31),
        }));
        entries.push(serde_json::json!({
            "id": 8,
            "name": "Outra",
            "favorite": false,
            "recipe": user_recipe(0.42),
        }));
        serde_json::json!({
            "live": user_recipe(0.31),
            "draft": user_recipe(0.31),
            "draft_name": "Minha",
            "entries": entries,
            "next_id": 9,
        })
        .to_string()
    }

    fn load_book(json: &str) -> Book {
        serde_json::from_str::<Book>(json)
            .expect("book json")
            .repaired()
    }

    #[test]
    fn saving_over_the_live_look_keeps_its_id_and_the_projector_picture() {
        let mut book = Book::seeded(0);
        book.draft = user_recipe(0.33);
        let mine = book.save_as_new("Minha");
        book.put_live("Minha");
        let live = book.live().clone();
        book.draft = user_recipe(0.77);
        assert!(book.overwrite(mine, "Renomeada"));
        assert_eq!(book.live(), &live, "Salvar leaves the projector");
        assert_eq!(book.live_id(), Some(mine));
        assert_eq!(book.entry(mine).unwrap().name, "Renomeada");
        assert!(!book.remove(mine), "the look on air stays");
        assert!(book.entry(mine).is_some());
    }

    #[test]
    fn a_six_look_book_lets_the_users_entries_7_and_8_be_overwritten() {
        let mut book = load_book(&six_look_book_json());
        assert!(!book.is_stock(7), "entry 7 is the user's");
        assert!(!book.is_stock(8), "entry 8 is the user's");
        for look in LOOKS.iter().take(6) {
            let stock = look_named(&book, &format!("look:{}", look.id));
            assert!(book.is_stock(stock.id), "{}", look.id);
        }
        book.draft = user_recipe(0.55);
        assert!(book.overwrite(7, ""));
        assert!((book.entry(7).unwrap().recipe.brightness - 0.55).abs() < 1e-6);
        book.draft = user_recipe(0.66);
        assert!(book.overwrite(8, "Renomeada"));
        assert_eq!(book.entry(8).unwrap().name, "Renomeada");
        let stock = look_named(&book, "look:aurora");
        let before = stock.clone();
        book.draft = user_recipe(0.12);
        assert!(!book.overwrite(stock.id, "Nova"));
        assert_eq!(book.entry(stock.id), Some(&before));
    }

    #[test]
    fn a_six_look_book_gains_the_two_missing_looks_once() {
        let mut book = load_book(&six_look_book_json());
        let stars = LOOKS
            .iter()
            .find(|look| look.id == "aurora-stars")
            .expect("aurora-stars");
        let dawn = LOOKS.iter().find(|look| look.id == "dawn").expect("dawn");
        let stars_print = fingerprint(&stars.recipe);
        let dawn_print = fingerprint(&dawn.recipe);
        assert!(
            book.entries()
                .iter()
                .any(|entry| fingerprint(&entry.recipe) == stars_print),
            "aurora-stars is added"
        );
        assert!(
            book.entries()
                .iter()
                .any(|entry| fingerprint(&entry.recipe) == dawn_print),
            "dawn is added"
        );
        assert_eq!(book.entry(7).unwrap().name, "Minha");
        assert!(book.entry(7).unwrap().favorite);
        assert_eq!(book.entry(8).unwrap().name, "Outra");
        assert_eq!(book.live_id(), Some(7));
        let added = look_named(&book, "look:dawn");
        assert!(book.remove(added.id));
        let json = serde_json::to_string(&book).expect("save");
        let again = load_book(&json);
        assert!(
            again
                .entries()
                .iter()
                .all(|entry| fingerprint(&entry.recipe) != dawn_print),
            "a deleted stock look stays deleted"
        );
        assert!(
            again
                .entries()
                .iter()
                .any(|entry| fingerprint(&entry.recipe) == stars_print)
        );
        assert_eq!(again.entry(7).unwrap().name, "Minha");
        assert!(again.entry(7).unwrap().favorite);
    }

    #[test]
    fn a_book_saved_today_loads_with_the_same_live_look_names_and_favourites() {
        let mut book = Book::seeded(2);
        let silk = look_named(&book, "look:silk").id;
        book.toggle_favorite(silk);
        book.draft = user_recipe(0.28);
        let mine = book.save_as_new("Minha");
        book.put_live("Minha");
        book.toggle_favorite(mine);
        let live = book.live().clone();
        let names: Vec<(u64, String, bool)> = book
            .entries()
            .iter()
            .map(|entry| (entry.id, entry.name.clone(), entry.favorite))
            .collect();
        let mut value = serde_json::to_value(&book).expect("save");
        if let Some(object) = value.as_object_mut() {
            object.remove("live_entry");
            object.remove("given_looks");
        }
        let loaded = serde_json::from_value::<Book>(value)
            .expect("today's book")
            .repaired();
        assert_eq!(loaded.live(), &live);
        assert_eq!(loaded.live_id(), Some(mine));
        let loaded_names: Vec<(u64, String, bool)> = loaded
            .entries()
            .iter()
            .map(|entry| (entry.id, entry.name.clone(), entry.favorite))
            .collect();
        assert_eq!(loaded_names, names);
        assert_eq!(loaded.entries().len(), names.len(), "no look is duplicated");
    }
    #[test]
    fn a_removed_look_goes_back_where_it_stood() {
        let mut book = Book::seeded(0);
        let id = book.entries()[1].id;
        let (at, entry) = book.position(id).unwrap();
        assert!(book.remove(id));
        assert!(book.restore(at, entry.clone()));
        assert_eq!(book.entries()[1], entry);
        assert!(!book.restore(at, entry), "it is there already");
    }

    #[test]
    fn a_saved_look_is_renamed_and_a_ready_one_is_not() {
        let mut book = Book::seeded(0);
        let stock = book.live_id().unwrap();
        assert!(book.is_stock(stock));
        assert!(!book.rename(stock, "Culto"));
        let mut recipe = book.entry(stock).unwrap().recipe.clone();
        recipe.loop_seconds += 1.0;
        let saved = book.remember(&recipe, "Meu");
        assert!(!book.is_stock(saved));
        assert!(!book.rename(saved, "  "));
        assert!(book.rename(saved, " Batismo "));
        assert_eq!(book.entry(saved).unwrap().name, "Batismo");
    }
}
