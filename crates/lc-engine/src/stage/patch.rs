//! The patch: a fixture's universe and address, swapping its type, its colour tag, notes
//! and name, and adding fixture types from the catalogue.

use crate::Engine;
use crate::fixtures;
use crate::tr;
use crate::trf;
use lc_model::MAX_UNIVERSES;

impl Engine {
    /// Patch: universe and address of a fixture. Refuses an overlap.
    pub fn patch(&mut self, id: u32, universe: u16, addr: u16) -> bool {
        self.undo_push_stage();
        let Some(fixture) = self.show.fixture(id) else {
            return false;
        };
        let footprint = self.show.footprint(fixture);
        if universe == 0 || universe > MAX_UNIVERSES || addr == 0 || addr + footprint - 1 > 512 {
            self.warn(&trf(
                "Universe 1 to {}, address 1 to {}",
                &[&MAX_UNIVERSES, &(513 - footprint)],
            ));
            return false;
        }
        if let Some(other) = self.show.clash(Some(id), universe, addr, footprint) {
            let message = format!(
                "Overlaps {} at {}.{:03}",
                other.name, other.universe, other.addr
            );
            self.warn(&message);
            return false;
        }
        if let Some(fixture) = self
            .show
            .fixtures
            .iter_mut()
            .find(|fixture| fixture.id == id)
        {
            (fixture.universe, fixture.addr) = (universe, addr);
        }
        self.changed();
        true
    }

    /// Swaps fixtures for another type (D93): same numbers, same place, so every scene still
    /// finds them; scenes keep their values per attribute, and what the new type can't do is
    /// left out of its output. A fixture keeps its address when the new type still fits there,
    /// else it moves to the next free one. Names that were the type's own follow the new type.
    pub fn swap_type(&mut self, ids: &[u32], kind: &str) {
        let Some(to) = self.show.fixture_type(kind).cloned() else {
            return self.warn(tr("Pick a fixture type first"));
        };
        let ids: Vec<u32> = ids
            .iter()
            .copied()
            .filter(|id| self.show.fixture(*id).is_some_and(|lamp| lamp.kind != kind))
            .collect();
        if ids.is_empty() {
            return self.warn(&trf("Select fixtures that are not {} yet", &[&to.name]));
        }
        if to.floor
            && ids.iter().any(|id| {
                self.show
                    .fixture(*id)
                    .is_some_and(|lamp| lamp.truss.is_some())
            })
        {
            return self.warn(&trf(
                "A {} stands on the floor, not on a truss",
                &[&to.name.to_lowercase()],
            ));
        }
        self.undo_push_fixtures();
        let mut moved = 0;
        for id in &ids {
            let old = self
                .show
                .fixture(*id)
                .and_then(|lamp| fixture_type_name(&self.show, &lamp.kind));
            let Some(fixture) = self
                .show
                .fixtures
                .iter_mut()
                .find(|fixture| fixture.id == *id)
            else {
                continue;
            };
            if let Some(old) = old
                && let Some(n) = fixture.name.strip_prefix(&format!("{old} "))
            {
                fixture.name = format!("{} {n}", to.name);
            }
            fixture.kind = kind.to_owned();
            let fixture = fixture.clone();
            let footprint = self.show.footprint(&fixture);
            if (fixture.addr + footprint - 1 > 512
                || self
                    .show
                    .clash(Some(fixture.id), fixture.universe, fixture.addr, footprint)
                    .is_some())
                && let Some(free_address) =
                    self.show
                        .next_free(Some(fixture.id), fixture.universe, footprint)
                && let Some(other) = self
                    .show
                    .fixtures
                    .iter_mut()
                    .find(|other| other.id == fixture.id)
            {
                other.addr = free_address;
                moved += 1;
            }
        }
        self.changed();
        let count = ids.len();
        let mut message = trf(
            "{} now {}; scenes kept (Undo swaps back)",
            &[&fixtures(count), &to.name],
        );
        if moved > 0 {
            message += &trf(". {} got a new DMX address", &[&moved]);
        }
        self.say(&message);
    }

    /// Moves a fixture to the next free address in its universe.
    pub fn patch_next_free(&mut self, id: u32) -> bool {
        self.undo_push_stage();
        let Some(fixture) = self.show.fixture(id) else {
            return false;
        };
        let footprint = self.show.footprint(fixture);
        let universe = fixture.universe;
        match self.show.next_free(Some(id), universe, footprint) {
            Some(address) => self.patch(id, universe, address),
            None => {
                self.warn(&trf("Universe {} is full", &[&universe]));
                false
            }
        }
    }

    /// Gives these fixtures your own colour, or none (fixture personalities, Zyad 21 Dec).
    pub fn tag_fixtures(&mut self, ids: &[u32], tag: Option<[u8; 3]>) {
        self.undo_push_stage();
        let mut count = 0;
        for fixture in &mut self.show.fixtures {
            if ids.contains(&fixture.id) && fixture.tag != tag {
                fixture.tag = tag;
                count += 1;
            }
        }
        if count > 0 {
            self.changed();
        }
    }

    /// Your notes about a fixture, shown on Zcenery Live.
    pub fn set_fixture_notes(&mut self, id: u32, notes: &str) {
        let notes: String = notes.trim().chars().take(lc_model::MAX_NOTES).collect();
        if self
            .show
            .fixture(id)
            .is_none_or(|fixture| fixture.notes == notes)
        {
            return;
        }
        self.undo_push_stage();
        if let Some(fixture) = self.show.fixtures.iter_mut().find(|lamp| lamp.id == id) {
            fixture.notes = notes;
            self.changed();
        }
    }

    pub fn rename_fixture(&mut self, id: u32, name: &str) {
        self.undo_push_stage();
        let name = name.trim();
        if let Some(fixture) = self
            .show
            .fixtures
            .iter_mut()
            .find(|lamp| lamp.id == id)
            .filter(|_| !name.is_empty())
        {
            name.clone_into(&mut fixture.name);
            self.changed();
        }
    }

    /// Adds a fixture type from an Open Fixture Library file; returns its key.
    pub fn import_ofl(&mut self, text: &str) -> Option<String> {
        let parsed = serde_json::from_str(text)
            .ok()
            .and_then(|json| lc_model::fixture_types::from_ofl(&json));
        let Some(along) = parsed else {
            self.warn(tr("This is not an Open Fixture Library fixture file"));
            return None;
        };
        let name = along.name.clone();
        let key = self.show.add_type(along);
        self.changed();
        self.say(&trf("{} added to the fixture library", &[&name]));
        Some(key)
    }

    /// Adds a real fixture from the catalogue (D98) in DMX mode `mode`; returns its key, so
    /// it can be added or swapped in.
    pub fn add_real(
        &mut self,
        real: &lc_model::open_fixture_library::CatalogueFixture,
        mode: usize,
    ) -> String {
        self.undo_push_stage();
        let kind_type = real.to_type(mode);
        let what = format!(
            "{} {} ({} ch)",
            real.brand,
            kind_type.name,
            kind_type.footprint()
        );
        let key = self.show.add_type(kind_type);
        self.changed();
        self.say(&trf(
            "{} is ready: + Add fixture, or Swap the selected",
            &[&what],
        ));
        key
    }

    /// Makes generic fixtures real ones (Zyad, 24 Dec: real lights in his older shows too):
    /// the real type joins My fixtures in DMX mode `mode`, and the fixtures are swapped
    /// for it, keeping their place and scenes.
    pub fn make_real(
        &mut self,
        ids: &[u32],
        real: &lc_model::open_fixture_library::CatalogueFixture,
        mode: usize,
    ) {
        let key = self.add_real(real, mode);
        self.swap_type(ids, &key);
    }

    /// Puts fixtures of one real type in another of its DMX modes (Zyad, 24 Dec). They
    /// become that mode's type, which is made once; scenes keep what the fixtures do,
    /// and a fixture whose new footprint overlaps another moves to the next free address,
    /// as with a swap. One undo puts them back.
    pub fn set_mode(&mut self, ids: &[u32], mode: &str) {
        let Some(kind) = ids
            .first()
            .and_then(|id| self.show.fixture(*id))
            .map(|fixture| fixture.kind.clone())
        else {
            return self.warn(tr("Select fixtures first"));
        };
        let Some(in_mode) = self
            .show
            .fixture_type(&kind)
            .and_then(|kind_type| kind_type.in_mode(mode))
        else {
            return self.warn(&trf("No DMX mode called {}", &[&mode]));
        };
        let key = self.show.add_type(in_mode);
        self.swap_type(ids, &key);
    }

    /// How many fixtures in the show are of this type.
    #[must_use]
    pub fn fixtures_of_type(&self, key: &str) -> usize {
        self.show
            .fixtures
            .iter()
            .filter(|fixture| fixture.kind == key)
            .count()
    }

    /// Takes one of My fixtures out of the show's fixture library, with one undo step.
    /// A type that fixtures in the show still use stays: delete those fixtures first.
    pub fn remove_type(&mut self, key: &str) {
        let used = self.fixtures_of_type(key);
        if used > 0 {
            return self.warn(&trf(
                "{} fixtures in the show use this type. Delete them first",
                &[&used],
            ));
        }
        self.undo_push_stage();
        if let Some(removed) = self.show.types.remove(key) {
            self.changed();
            self.say(&trf("{} taken out of My fixtures", &[&removed.name]));
        }
    }
}

/// The name of a fixture type, if the show knows it.
fn fixture_type_name(show: &lc_model::Show, kind: &str) -> Option<String> {
    show.fixture_type(kind)
        .map(|kind_type| kind_type.name.clone())
}
