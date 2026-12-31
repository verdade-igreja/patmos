//! Which template applies, and the in-memory copy of the saved looks.
//!
//! The item's template, then the song's default, then the run order's (the event's), then the one
//! named as [`Template::standard`] ("Padrão"). The app keeps that list in memory. Saving a template increases its revision, so
//! its [`TemplateKey`] changes and the output crossfades. A key from the fade that just started
//! still resolves to the look it had.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use patmos_core::{SlideRule, Template, TemplateKey};
use patmos_library::{EventId, ItemId, Library, LibraryError, RunItem, SongId, TemplateId};

/// Previous looks kept so a running crossfade can still paint the key it started with.
const HISTORY_MAX: usize = 8;

/// One saved look and the revision used to build its [`TemplateKey`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CachedTemplate {
    pub id: TemplateId,
    pub template: Template,
    /// Increases when this id is saved with a different look. Starts at 0.
    pub revision: u32,
}

impl CachedTemplate {
    /// Low 32 bits are the template id. High 32 bits are the revision.
    ///
    /// A stored id is at least 1, so revision 0 is never [`TemplateKey`]`(0)`. That key stays
    /// the unresolved [`Template::standard`].
    pub(crate) fn key(&self) -> TemplateKey {
        let id_bits = u64::try_from(self.id.0).unwrap_or(0) & 0xFFFF_FFFF;
        TemplateKey((u64::from(self.revision) << 32) | id_bits)
    }

    fn resolved(&self) -> ResolvedTemplate {
        ResolvedTemplate {
            id: Some(self.id),
            key: self.key(),
            template: self.template.clone(),
        }
    }
}

/// The look that applies, ready to drive rows, the background chain and the output.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ResolvedTemplate {
    /// `None` only when no saved template is named "Padrão". `key` is then [`TemplateKey`]`(0)`.
    pub id: Option<TemplateId>,
    pub key: TemplateKey,
    pub template: Template,
}

/// Item template, else the song's default, else the run order's (`event`), else the template
/// named as [`Template::standard`].
///
/// An id that is not in `known` is skipped. When nothing is named "Padrão", the result is
/// [`Template::standard`] with [`TemplateKey`]`(0)`.
pub(crate) fn resolve_chain(
    item: Option<TemplateId>,
    song: Option<TemplateId>,
    event: Option<TemplateId>,
    known: &[CachedTemplate],
) -> ResolvedTemplate {
    for id in [item, song, event].into_iter().flatten() {
        if let Some(found) = find(known, id) {
            return found.resolved();
        }
    }
    if let Some(found) = find_named(known, &Template::standard().name) {
        return found.resolved();
    }
    ResolvedTemplate {
        id: None,
        key: TemplateKey(0),
        template: Template::standard(),
    }
}

/// Lines per slide that the app counts slides with: the version's own rule when it chose one
/// (a whole paragraph is as many lines as a section can have), else the model's `max_lines`.
pub(crate) fn effective_lines(model_lines: usize, own_rule: Option<SlideRule>) -> usize {
    match own_rule {
        None => model_lines,
        Some(SlideRule::Paragraph) => usize::MAX,
        Some(SlideRule::Lines(lines)) => lines.max(1),
    }
}

fn find(known: &[CachedTemplate], id: TemplateId) -> Option<&CachedTemplate> {
    known.iter().find(|cached| cached.id == id)
}

fn find_named<'a>(known: &'a [CachedTemplate], name: &str) -> Option<&'a CachedTemplate> {
    known.iter().find(|cached| cached.template.name == name)
}

/// Templates and the event and item assignments, kept in memory.
#[derive(Clone, Debug)]
pub(crate) struct TemplateStore {
    templates: Vec<CachedTemplate>,
    /// Looks replaced by a save, oldest first. A fade can still paint them.
    history: Vec<(TemplateKey, Template)>,
    event: Option<TemplateId>,
    items: HashMap<ItemId, TemplateId>,
    /// The default model of each song in the run order.
    songs: HashMap<SongId, TemplateId>,
    /// The song each song item plays.
    item_songs: HashMap<ItemId, SongId>,
    /// Lines per slide of an item whose version chose its own rule.
    own_rules: HashMap<ItemId, SlideRule>,
    /// What [`Self::snapshot`] hands out, built when the looks change and not on every frame.
    snapshot: TemplateSnapshot,
    /// Saved looks keep the version already loaded: "Mudar só quando eu terminar".
    held: bool,
}

impl TemplateStore {
    pub(crate) fn empty() -> Self {
        Self {
            templates: Vec::new(),
            history: Vec::new(),
            event: None,
            items: HashMap::new(),
            songs: HashMap::new(),
            item_songs: HashMap::new(),
            own_rules: HashMap::new(),
            snapshot: TemplateSnapshot {
                looks: Arc::new(Vec::new()),
            },
            held: false,
        }
    }

    /// Reads every template and the assignments for `event` and `items`.
    pub(crate) fn load(
        library: &Library,
        event: EventId,
        items: &[RunItem],
    ) -> Result<Self, LibraryError> {
        let mut store = Self::empty();
        store.reload(library, event, items)?;
        Ok(store)
    }

    /// Replaces the cached looks and assignments.
    ///
    /// A template whose stored look changed keeps its id and takes the next revision, so the
    /// key on the output changes. An unchanged look keeps its revision. Call this after a
    /// template is saved, assigned or deleted, and when the open event changes.
    pub(crate) fn reload(
        &mut self,
        library: &Library,
        event: EventId,
        items: &[RunItem],
    ) -> Result<(), LibraryError> {
        let rows = library.templates()?;
        let event_template = library.event_template(event)?;
        let mut assigned = HashMap::new();
        let mut songs = HashMap::new();
        let mut item_songs = HashMap::new();
        let mut own_rules = HashMap::new();
        for item in items {
            let Some(song) = item.as_song() else {
                continue;
            };
            if let Some(id) = library.item_template(song.id)? {
                assigned.insert(song.id, id);
            }
            item_songs.insert(song.id, song.song);
            if let Some(id) = library.song_template(song.song)? {
                songs.insert(song.song, id);
            }
            if let Some(rule) = library.item_own_rule(song.id)? {
                own_rules.insert(song.id, rule);
            }
        }
        self.reload_rows(rows);
        self.event = event_template;
        self.items = assigned;
        self.songs = songs;
        self.item_songs = item_songs;
        self.own_rules = own_rules;
        Ok(())
    }

    /// While held, a reload keeps every look it already has, so the output does not follow
    /// the edits. Reload after letting go to take them all at once.
    pub(crate) fn hold(&mut self, on: bool) {
        self.held = on;
    }

    /// The template for `item`: its own, else its song's default, else the event's, else
    /// "Padrão". Its `max_lines` is the version's own rule when the item's version chose one.
    pub(crate) fn resolve(&self, item: Option<ItemId>) -> ResolvedTemplate {
        let item_template = item.and_then(|id| self.items.get(&id).copied());
        let song_template = item
            .and_then(|id| self.item_songs.get(&id))
            .and_then(|song| self.songs.get(song).copied());
        let mut resolved = resolve_chain(item_template, song_template, self.event, &self.templates);
        let own = item.and_then(|id| self.own_rules.get(&id).copied());
        resolved.template.max_lines = effective_lines(resolved.template.max_lines, own);
        resolved
    }

    /// The look of the selection. An item follows its chain. A library song that is not in the run
    /// order has no item: its own model (`library_song`) comes before the run order's.
    pub(crate) fn resolve_selection(
        &self,
        item: Option<ItemId>,
        library_song: Option<TemplateId>,
    ) -> ResolvedTemplate {
        if item.is_some() {
            return self.resolve(item);
        }
        resolve_chain(None, library_song, self.event, &self.templates)
    }

    /// Every saved model, in the library's order: its id and its name.
    pub(crate) fn models(&self) -> Vec<(TemplateId, String)> {
        self.templates
            .iter()
            .map(|cached| (cached.id, cached.template.name.clone()))
            .collect()
    }

    /// The look for `key`, including one a fade is still leaving. An unknown key, including
    /// [`TemplateKey`]`(0)`, is [`Template::standard`].
    pub(crate) fn lookup(&self, key: TemplateKey) -> Cow<'_, Template> {
        stored_template(key, &self.snapshot.looks)
    }

    /// Current looks plus the ones a fade may still be leaving.
    /// The looks the output can paint. Cheap: a shared list, rebuilt only on a reload.
    pub(crate) fn snapshot(&self) -> TemplateSnapshot {
        self.snapshot.clone()
    }

    /// True while `snapshot` is the one [`Self::snapshot`] would hand out.
    pub(crate) fn is_snapshot(&self, snapshot: &TemplateSnapshot) -> bool {
        Arc::ptr_eq(&self.snapshot.looks, &snapshot.looks)
    }

    /// Saved templates in list order: the one named "Padrão" first, then by name.
    pub(crate) fn list(&self) -> Vec<(TemplateId, String)> {
        self.templates
            .iter()
            .map(|cached| (cached.id, cached.template.name.clone()))
            .collect()
    }

    /// The item's own template. `None` means the item uses the event's.
    pub(crate) fn item_assignment(&self, item: ItemId) -> Option<TemplateId> {
        self.items.get(&item).copied()
    }

    fn looks(&self) -> Vec<(TemplateKey, Template)> {
        let mut looks = Vec::with_capacity(self.templates.len() + self.history.len());
        for cached in &self.templates {
            looks.push((cached.key(), cached.template.clone()));
        }
        looks.extend(self.history.iter().cloned());
        looks
    }

    fn reload_rows(&mut self, rows: Vec<(TemplateId, Template)>) {
        let mut next = Vec::with_capacity(rows.len());
        for (id, template) in rows {
            let Some(old) = find(&self.templates, id).cloned() else {
                next.push(CachedTemplate {
                    id,
                    template,
                    revision: 0,
                });
                continue;
            };
            if self.held || old.template == template {
                next.push(old);
                continue;
            }
            self.remember(old.key(), old.template.clone());
            next.push(CachedTemplate {
                id,
                template,
                revision: old.revision.wrapping_add(1),
            });
        }
        let removed: Vec<_> = self
            .templates
            .iter()
            .filter(|old| !next.iter().any(|cached| cached.id == old.id))
            .cloned()
            .collect();
        for old in removed {
            self.remember(old.key(), old.template);
        }
        self.templates = next;
        self.snapshot = TemplateSnapshot {
            looks: Arc::new(self.looks()),
        };
    }

    fn remember(&mut self, key: TemplateKey, template: Template) {
        self.history.retain(|(stored, _)| *stored != key);
        self.history.push((key, template));
        let overflow = self.history.len().saturating_sub(HISTORY_MAX);
        self.history.drain(0..overflow);
    }
}

/// Looks the output viewport can paint without borrowing the operator window.
#[derive(Clone, Debug)]
pub(crate) struct TemplateSnapshot {
    looks: Arc<Vec<(TemplateKey, Template)>>,
}

impl TemplateSnapshot {
    pub(crate) fn lookup(&self, key: TemplateKey) -> Cow<'_, Template> {
        stored_template(key, &self.looks)
    }
}

fn stored_template(key: TemplateKey, looks: &[(TemplateKey, Template)]) -> Cow<'_, Template> {
    looks
        .iter()
        .find(|(stored, _)| *stored == key)
        .map(|(_, template)| Cow::Borrowed(template))
        .unwrap_or_else(|| Cow::Owned(Template::standard()))
}

#[cfg(test)]
mod tests {
    use super::{CachedTemplate, TemplateStore, effective_lines, resolve_chain};
    use patmos_core::{SlideRule, Template, TemplateKey};
    use patmos_library::{ItemId, Library, SongId, TemplateId};

    /// The chain for a song with no default model.
    fn resolve_template(
        item: Option<TemplateId>,
        event: Option<TemplateId>,
        known: &[CachedTemplate],
    ) -> super::ResolvedTemplate {
        resolve_chain(item, None, event, known)
    }

    fn cached(id: i64, name: &str, max_lines: usize) -> CachedTemplate {
        let mut template = Template::standard();
        template.name = name.to_owned();
        template.max_lines = max_lines;
        CachedTemplate {
            id: TemplateId(id),
            template,
            revision: 0,
        }
    }

    #[test]
    fn the_item_template_wins_over_the_event_and_padrao() {
        let known = vec![
            cached(1, "Padrão", 2),
            cached(2, "Culto", 4),
            cached(3, "Noite", 6),
        ];
        let resolved = resolve_template(Some(TemplateId(3)), Some(TemplateId(2)), &known);
        assert_eq!(resolved.id, Some(TemplateId(3)));
        assert_eq!(resolved.template.name, "Noite");
        assert_eq!(resolved.template.max_lines, 6);
        assert_eq!(resolved.key, TemplateKey(3));
    }

    #[test]
    fn the_event_template_is_used_when_the_item_has_none() {
        let known = vec![cached(1, "Padrão", 2), cached(2, "Culto", 4)];
        let resolved = resolve_template(None, Some(TemplateId(2)), &known);
        assert_eq!(resolved.id, Some(TemplateId(2)));
        assert_eq!(resolved.template.name, "Culto");
        assert_eq!(resolved.template.max_lines, 4);
        assert_eq!(resolved.key, TemplateKey(2));
    }

    #[test]
    fn neither_item_nor_event_uses_the_template_named_padrao() {
        let known = vec![cached(4, "Culto", 4), cached(7, "Padrão", 3)];
        let resolved = resolve_template(None, None, &known);
        assert_eq!(resolved.id, Some(TemplateId(7)));
        assert_eq!(resolved.template, known[1].template);
        assert_eq!(resolved.key, TemplateKey(7));

        // A missing id is skipped, the same as none.
        let missing = resolve_template(Some(TemplateId(99)), Some(TemplateId(98)), &known);
        assert_eq!(missing, resolved);
        let event_missing = resolve_template(Some(TemplateId(99)), Some(TemplateId(4)), &known);
        assert_eq!(event_missing.id, Some(TemplateId(4)));
    }

    #[test]
    fn no_saved_padrao_is_the_standard_look_at_key_zero() {
        let known = vec![cached(1, "Principal", 5)];
        let resolved = resolve_template(None, None, &known);
        assert_eq!(resolved.id, None);
        assert_eq!(resolved.key, TemplateKey(0));
        assert_eq!(resolved.template, Template::standard());
        assert_eq!(resolve_template(None, None, &[]).key, TemplateKey(0));
    }

    #[test]
    fn a_saved_change_bumps_the_key_and_the_old_look_still_resolves() {
        let mut store = TemplateStore::empty();
        let mut culto = Template::standard();
        culto.name = "Culto".to_owned();
        culto.max_lines = 4;
        store.reload_rows(vec![
            (TemplateId(1), Template::standard()),
            (TemplateId(2), culto.clone()),
        ]);
        let before = store.resolve(None);
        assert_eq!(before.id, Some(TemplateId(1)));
        assert_eq!(before.key, TemplateKey(1));

        culto.max_lines = 8;
        store.reload_rows(vec![
            (TemplateId(1), Template::standard()),
            (TemplateId(2), culto.clone()),
        ]);
        let item = store.resolve(Some(patmos_library::ItemId(1)));
        // No item assignment: still "Padrão", and its key did not change.
        assert_eq!(item.key, TemplateKey(1));
        let event = resolve_template(None, Some(TemplateId(2)), &store.templates);
        assert_eq!(event.template.max_lines, 8);
        assert_eq!(event.key, TemplateKey((1 << 32) | 2));
        assert_eq!(store.lookup(TemplateKey(2)).max_lines, 4);
        assert_eq!(store.lookup(event.key).max_lines, 8);
        assert_eq!(*store.lookup(TemplateKey(0)), Template::standard());

        // Saving the same look again does not move the key.
        store.reload_rows(vec![
            (TemplateId(1), Template::standard()),
            (TemplateId(2), culto),
        ]);
        assert_eq!(
            resolve_template(None, Some(TemplateId(2)), &store.templates).key,
            event.key
        );
    }

    fn chain_known() -> Vec<CachedTemplate> {
        vec![
            cached(1, "Padrão", 2),
            cached(2, "Culto", 4),
            cached(3, "Música", 5),
            cached(4, "Item", 6),
        ]
    }

    #[test]
    fn the_chain_goes_item_then_song_then_run_order_then_padrao() {
        let known = chain_known();
        let (item, song, event) = (
            Some(TemplateId(4)),
            Some(TemplateId(3)),
            Some(TemplateId(2)),
        );
        assert_eq!(resolve_chain(item, song, event, &known).id, item);
        assert_eq!(resolve_chain(None, song, event, &known).id, song);
        assert_eq!(resolve_chain(None, None, event, &known).id, event);
        assert_eq!(
            resolve_chain(None, None, None, &known).id,
            Some(TemplateId(1))
        );
        // The two-step form keeps meaning item, run order, "Padrão".
        assert_eq!(resolve_template(None, event, &known).id, event);
    }

    #[test]
    fn a_missing_model_in_the_chain_is_skipped_to_the_next_step() {
        let known = chain_known();
        let gone = Some(TemplateId(99));
        let event = Some(TemplateId(2));
        assert_eq!(
            resolve_chain(gone, Some(TemplateId(3)), event, &known).id,
            Some(TemplateId(3))
        );
        assert_eq!(resolve_chain(gone, gone, event, &known).id, event);
        assert_eq!(
            resolve_chain(gone, gone, gone, &known).id,
            Some(TemplateId(1))
        );
    }

    #[test]
    fn the_store_resolves_an_item_through_its_song() {
        let mut store = TemplateStore::empty();
        let mut rows = vec![(TemplateId(1), Template::standard())];
        for (id, name, lines) in [(2, "Culto", 4), (3, "Música", 5)] {
            let mut template = Template::standard();
            template.name = name.to_owned();
            template.max_lines = lines;
            rows.push((TemplateId(id), template));
        }
        store.reload_rows(rows);
        let (item, other) = (ItemId(10), ItemId(11));
        store.item_songs.insert(item, SongId(7));
        store.item_songs.insert(other, SongId(8));
        store.songs.insert(SongId(7), TemplateId(3));
        store.event = Some(TemplateId(2));

        assert_eq!(store.resolve(Some(item)).id, Some(TemplateId(3)));
        assert_eq!(store.resolve(Some(item)).template.max_lines, 5);
        assert_eq!(store.resolve(Some(other)).id, Some(TemplateId(2)));
        assert_eq!(store.resolve(None).id, Some(TemplateId(2)));
        store.items.insert(item, TemplateId(1));
        assert_eq!(store.resolve(Some(item)).id, Some(TemplateId(1)));
    }

    #[test]
    fn model_lines_apply_to_a_version_without_its_own_rule_and_not_to_one_with() {
        assert_eq!(effective_lines(5, None), 5);
        assert_eq!(effective_lines(5, Some(SlideRule::Lines(3))), 3);
        assert_eq!(effective_lines(5, Some(SlideRule::Lines(0))), 1);
        assert_eq!(effective_lines(5, Some(SlideRule::Paragraph)), usize::MAX);

        let mut store = TemplateStore::empty();
        let mut model = Template::standard();
        model.max_lines = 5;
        store.reload_rows(vec![(TemplateId(1), model)]);
        let (plain, own) = (ItemId(1), ItemId(2));
        store.own_rules.insert(own, SlideRule::Lines(3));
        assert_eq!(store.resolve(Some(plain)).template.max_lines, 5);
        assert_eq!(store.resolve(Some(own)).template.max_lines, 3);
        // The look that paints is the model's either way.
        assert_eq!(store.resolve(Some(own)).key, store.resolve(Some(plain)).key);
    }

    #[test]
    fn a_library_song_model_and_version_rule_reach_the_store_and_deleting_unlinks() {
        let mut library = Library::open_in_memory().expect("library");
        let event = library.create_event("2026-11-28", "Culto").unwrap();
        let song = library
            .add_song(&patmos_core::Song::from_pasted(
                "Canto",
                "a
b
c
d
e
f",
            ))
            .unwrap();
        let item = library.add_item(event, song).unwrap();
        let mut model = Template::standard();
        model.name = "Música".to_owned();
        model.max_lines = 3;
        let model_id = library.add_template(&model).unwrap();
        library.set_song_template(song, Some(model_id)).unwrap();

        let load = |library: &Library| {
            let items = library.run_order(event).unwrap();
            TemplateStore::load(library, event, &items).unwrap()
        };
        let store = load(&library);
        assert_eq!(store.resolve(Some(item)).id, Some(model_id));
        assert_eq!(store.resolve(Some(item)).template.max_lines, 3);

        let version = library.versions(song).unwrap()[0].id;
        library
            .set_version_rule(version, Some(SlideRule::Lines(1)))
            .unwrap();
        let store = load(&library);
        assert_eq!(store.resolve(Some(item)).id, Some(model_id));
        assert_eq!(store.resolve(Some(item)).template.max_lines, 1);

        library.delete_template(model_id).unwrap();
        let store = load(&library);
        let resolved = store.resolve(Some(item));
        assert_ne!(resolved.id, Some(model_id));
        assert_eq!(resolved.template.name, "Padrão");
    }

    #[test]
    fn changing_the_song_model_moves_the_key_and_the_old_look_still_resolves() {
        let mut library = Library::open_in_memory().expect("library");
        let event = library.create_event("2026-11-28", "Culto").unwrap();
        let song = library
            .add_song(&patmos_core::Song::from_pasted("Canto", "a\nb"))
            .unwrap();
        let item = library.add_item(event, song).unwrap();
        let mut model = Template::standard();
        model.name = "Música".to_owned();
        model.max_lines = 4;
        let model_id = library.add_template(&model).unwrap();
        let items = library.run_order(event).unwrap();
        let mut store = TemplateStore::load(&library, event, &items).unwrap();
        let before = store.resolve(Some(item));
        library.set_song_template(song, Some(model_id)).unwrap();
        store.reload(&library, event, &items).unwrap();
        let after = store.resolve(Some(item));
        assert_ne!(before.key, after.key);
        // A frame that kept the earlier key (a frozen output) still paints its own look.
        assert_eq!(*store.lookup(before.key), before.template);
        assert_eq!(store.lookup(after.key).max_lines, 4);
    }
}
