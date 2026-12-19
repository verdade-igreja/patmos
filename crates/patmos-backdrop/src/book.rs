//! The saved looks. Putting a recipe on the projector remembers it once.
//!
//! Identity is [`fingerprint`]: the same picture is one entry, whether it was saved by
//! name or remembered because it went live.

use serde::{Deserialize, Serialize};

use crate::looks::LOOKS;
use crate::recipe::{Recipe, fingerprint};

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
        };
        for look in LOOKS.iter() {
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
        self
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

    /// A stock look: one of the seeded looks, which "Salvar" never changes.
    pub fn is_stock(&self, id: u64) -> bool {
        (1..=LOOKS.len() as u64).contains(&id)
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
        id
    }

    /// Forget `id`. The look on the projector cannot be removed; ids are never reused.
    pub fn remove(&mut self, id: u64) -> bool {
        let Some(index) = self.entries.iter().position(|entry| entry.id == id) else {
            return false;
        };
        if fingerprint(&self.entries[index].recipe) == fingerprint(&self.live) {
            return false;
        }
        self.entries.remove(index);
        true
    }

    /// The saved entry that is the picture on the projector.
    pub fn live_id(&self) -> Option<u64> {
        let print = fingerprint(&self.live);
        self.entries
            .iter()
            .find(|entry| fingerprint(&entry.recipe) == print)
            .map(|entry| entry.id)
    }

    /// A fresh draft: the default recipe, no name. The projector keeps its picture.
    pub fn new_draft(&mut self) {
        self.draft = Recipe::default();
        self.draft_name = String::new();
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
}
