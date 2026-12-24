//! Making and changing specials: adding one from the programmer, a look or a blackout,
//! setting, deleting and picking it.

use super::specials::special_name;
use crate::{Engine, tr, trf};
use lc_model::{PartialLook, Special, SpecialKind};
use std::collections::BTreeMap;

impl Engine {
    /// The specials of the scene being edited (D160).
    #[must_use]
    pub fn specials_being_edited(&self) -> &[Special] {
        &self.specials.being_edited
    }

    /// Adds a special of `kind` to the scene being edited, on the selection (stored as its
    /// group when it is one whole group), or on every lamp with nothing selected. Shown on
    /// stage at once.
    pub fn special_add(&mut self, kind: SpecialKind) {
        let Some(edit) = self.lineup.editing else {
            return;
        };
        let mut special = Special::new(kind);
        let mut sel = self.programmer.selection.clone();
        sel.sort_unstable();
        if !sel.is_empty() {
            let artist = self.artist(edit.artist);
            special.grp = self.artist_group_names(artist).into_iter().find(|group| {
                let mut ids = self.group_fixture_ids(group, artist);
                ids.sort_unstable();
                ids == sel
            });
            if special.grp.is_none() {
                special.ids = sel;
            }
        }
        self.specials.being_edited.push(special);
        self.special_set(self.specials.being_edited.len() - 1, None);
    }

    /// Adds a small scene of its own (D173) to the scene being edited: what the programmer
    /// holds for the selected fixtures (set them first, e.g. the front spots full white on
    /// the performer). Those fixtures then go back to the scene's own look in the
    /// programmer, so Store keeps the scene as it was. When the special is on, they take its
    /// look over the playing scene; the rest keep the scene.
    pub fn special_add_look(&mut self) {
        let Some(edit) = self.lineup.editing else {
            return;
        };
        if self.programmer.selection.is_empty() {
            return self.warn(tr(
                "Select the fixtures for the special and set them first (e.g. the front spots on the performer)",
            ));
        }
        let look: BTreeMap<u32, PartialLook> = self
            .programmer
            .selection
            .iter()
            .filter_map(|id| self.programmer.values.get(id).map(|values| (*id, *values)))
            .filter(|(_, values)| !values.is_empty())
            .collect();
        if look.is_empty() {
            return self.warn(tr(
                "Select the fixtures for the special and set them first (e.g. the front spots on the performer)",
            ));
        }
        // The scene keeps its own look on those fixtures.
        let artist = self.artist(edit.artist).cloned();
        let original = edit
            .scene
            .and_then(|scene_index| self.scene(edit.artist, edit.song, scene_index).cloned())
            .map(|scene| self.scene_values(&scene, artist.as_ref()))
            .unwrap_or_default();
        for id in look.keys() {
            match original.get(id) {
                Some(values) => {
                    self.programmer.values.insert(*id, *values);
                }
                None => {
                    self.programmer.values.remove(id);
                }
            }
        }
        let count = self
            .specials
            .being_edited
            .iter()
            .filter(|special| special.is_look())
            .count();
        let special = Special {
            name: trf("Special {}", &[&(count + 1)]),
            look,
            ..Special::new(SpecialKind::Look)
        };
        self.specials.being_edited.push(special);
        self.special_set(self.specials.being_edited.len() - 1, None);
    }

    /// A blackout special (D176): every fixture goes dark over the playing scene, except the
    /// ones selected (the door, the exit lights). Nothing selected: everything goes dark.
    pub fn special_add_blackout(&mut self) {
        if self.lineup.editing.is_none() {
            return;
        }
        let keep = &self.programmer.selection;
        let dark = PartialLook {
            dim: Some(0.0),
            ..PartialLook::default()
        };
        let look: BTreeMap<u32, PartialLook> = self
            .show
            .fixtures
            .iter()
            .map(|fixture| fixture.id)
            .filter(|id| !keep.contains(id))
            .map(|id| (id, dark))
            .collect();
        let special = Special {
            name: if keep.is_empty() {
                tr("Blackout").to_owned()
            } else {
                trf("Blackout except {}", &[&self.fixtures_name(keep)])
            },
            look,
            ..Special::new(SpecialKind::Look)
        };
        self.specials.being_edited.push(special);
        self.special_set(self.specials.being_edited.len() - 1, None);
    }

    /// Changes special `i` of the scene being edited (`None`: as it is) and shows it.
    pub fn special_set(&mut self, index: usize, special: Option<Special>) {
        let Some(edit) = self.lineup.editing else {
            return;
        };
        let Some(slot) = self.specials.being_edited.get_mut(index) else {
            return;
        };
        if let Some(new) = special {
            *slot = new;
        }
        let special = slot.clone();
        self.specials.hits.clear();
        self.shot(&special, edit.artist);
        let on = if special.go {
            tr("On Go")
        } else {
            tr("On its fader")
        };
        self.say(&format!("{}: {on}", special_name(special.kind)));
    }

    /// Takes special `i` out of the scene being edited.
    pub fn special_delete(&mut self, index: usize) {
        if index < self.specials.being_edited.len() {
            let special = self.specials.being_edited.remove(index);
            self.specials.hits.clear();
            self.say(&trf("{} deleted", &[&special_name(special.kind)]));
        }
    }

    /// Selects the fixtures of special `i` of the scene being edited.
    pub fn special_pick(&mut self, index: usize) {
        let (Some(edit), Some(special)) = (
            self.lineup.editing,
            self.specials.being_edited.get(index).cloned(),
        ) else {
            return;
        };
        let ids = self.special_ids(&special, edit.artist);
        self.select(ids);
    }
}
