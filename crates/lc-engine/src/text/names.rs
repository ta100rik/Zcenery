//! Names the operator can change, and their own colours and positions (palettes).

use crate::Engine;
use crate::tr;
use crate::trf;
use lc_model::{Attribute, PartialLook};

/// Something with a name the operator can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    Palette(usize),
    /// The operator's own effect preset.
    Preset(usize),
    /// The operator's own group (in `show.groups`): named in Studio with a real keyboard,
    /// picked on the console with a tap (Zyad, 21 Dec).
    Group(usize),
    /// A fixture, by its number (Zyad, 24 Dec: double-click renames in Studio).
    Fixture(u32),
    /// A set piece, by its place in the scenery.
    Piece(usize),
    /// An artist on the line-up.
    Artist(usize),
    /// A song: its artist and its place among their songs.
    Song(usize, usize),
    /// A scene: its artist, song and place in the song.
    Scene(usize, usize, usize),
}

impl Named {
    /// Whether the Rename dialog offers Delete for it: only the operator's own blocks.
    #[must_use]
    pub const fn can_be_deleted_there(self) -> bool {
        matches!(self, Self::Palette(_) | Self::Preset(_) | Self::Group(_))
    }
}

impl Engine {
    /// The name of something the operator can rename (empty when it is not there).
    #[must_use]
    pub fn name_of(&self, named: Named) -> String {
        let lineup = &self.show.lineup;
        let name = match named {
            Named::Palette(index) => self.show.palettes.get(index).map(|it| &it.name),
            Named::Preset(index) => self.show.presets.get(index).map(|it| &it.name),
            Named::Group(index) => self.show.groups.get(index).map(|it| &it.name),
            Named::Fixture(id) => self.show.fixture(id).map(|it| &it.name),
            Named::Piece(index) => self.show.scenery.get(index).map(|it| &it.name),
            Named::Artist(artist) => lineup.artists.get(artist).map(|it| &it.name),
            Named::Song(artist, song) => lineup
                .artists
                .get(artist)
                .and_then(|it| it.songs.get(song))
                .map(|it| &it.name),
            Named::Scene(artist, song, scene) => lineup
                .artists
                .get(artist)
                .and_then(|it| it.songs.get(song))
                .and_then(|it| it.scenes.get(scene))
                .map(|it| &it.name),
        };
        name.cloned().unwrap_or_default()
    }

    /// Where the name of `named` is kept, to change it.
    fn name_spot(&mut self, named: Named) -> Option<&mut String> {
        let show = &mut self.show;
        let artists = &mut show.lineup.artists;
        match named {
            Named::Palette(index) => show.palettes.get_mut(index).map(|it| &mut it.name),
            Named::Preset(index) => show.presets.get_mut(index).map(|it| &mut it.name),
            Named::Group(index) => show.groups.get_mut(index).map(|it| &mut it.name),
            Named::Fixture(id) => show
                .fixtures
                .iter_mut()
                .find(|it| it.id == id)
                .map(|it| &mut it.name),
            Named::Piece(index) => show.scenery.get_mut(index).map(|it| &mut it.name),
            Named::Artist(artist) => artists.get_mut(artist).map(|it| &mut it.name),
            Named::Song(artist, song) => artists
                .get_mut(artist)
                .and_then(|it| it.songs.get_mut(song))
                .map(|it| &mut it.name),
            Named::Scene(artist, song, scene) => artists
                .get_mut(artist)
                .and_then(|it| it.songs.get_mut(song))
                .and_then(|it| it.scenes.get_mut(scene))
                .map(|it| &mut it.name),
        }
    }

    /// Gives something a new name (at most 30 characters); one undo puts the old one back.
    pub fn rename(&mut self, named: Named, name: &str) {
        let name: String = name
            .trim()
            .chars()
            .filter(|letter| !letter.is_control())
            .take(30)
            .collect();
        if name.is_empty() {
            return self.warn(tr("Type a name first"));
        }
        if self.name_spot(named).is_none() {
            return self.warn(tr("Nothing to rename there"));
        }
        if self.name_of(named) == name {
            return;
        }
        self.undo_push_stage();
        if let Some(spot) = self.name_spot(named) {
            spot.clone_from(&name);
        }
        self.changed();
        self.say(&trf("Renamed to {}", &[&name]));
    }

    /// Stores the colour (or position) of the first selected fixture as the operator's own block.
    pub fn store_palette(&mut self, colour: bool) {
        let attrs: &[Attribute] = if colour {
            &[Attribute::Hue, Attribute::Sat]
        } else {
            &[Attribute::Pan, Attribute::Tilt]
        };
        let mut values = PartialLook::default();
        if let Some(found) = self.programmer.selection.iter().find_map(|id| {
            self.programmer
                .values
                .get(id)
                .filter(|values| attrs.iter().any(|attr| values.get(*attr).is_some()))
        }) {
            for attr in attrs {
                if let Some(x) = found.get(*attr) {
                    values.set(*attr, x);
                }
            }
        }
        let what = if colour { "Colour" } else { "Position" };
        if values.is_empty() {
            return self.warn(&trf(
                "Set a {} on the selection first",
                &[&what.to_lowercase()],
            ));
        }
        if self.show.palettes.len() >= 90 {
            return self.warn(tr("90 own colours and positions is the most"));
        }
        self.undo_push();
        let count = self
            .show
            .palettes
            .iter()
            .filter(|palette| palette.is_colour() == colour)
            .count()
            + 1;
        let name = format!("My {} {count}", what.to_lowercase());
        self.show.palettes.push(lc_model::Palette {
            name: name.clone(),
            values,
            aims: vec![],
        });
        self.changed();
        self.say(&trf("Stored {}. Tap and hold it to rename", &[&name]));
    }

    /// Which of the operator's own groups is group `index` of [`lc_model::Show::all_groups`]
    /// (None for the automatic and truss groups).
    #[must_use]
    pub fn own_group(&self, index: usize) -> Option<usize> {
        let all = self.show.all_groups();
        let (name, ids) = all.get(index)?;
        self.show
            .groups
            .iter()
            .position(|group| &group.name == name && &group.ids == ids)
    }

    /// Puts the selection in own group `index` instead of its fixtures.
    pub fn refill_group(&mut self, index: usize) {
        let mut ids = self.programmer.selection.clone();
        ids.sort_unstable();
        if ids.is_empty() {
            return self.warn(tr("Select fixtures first, then make the group"));
        }
        if index >= self.show.groups.len() {
            return;
        }
        self.undo_push();
        let count = ids.len();
        self.show.groups[index].ids = ids;
        let text = trf(
            "{} now has {}",
            &[&self.show.groups[index].name, &crate::fixtures(count)],
        );
        self.changed();
        self.say(&text);
    }

    pub fn delete_group(&mut self, index: usize) {
        if index < self.show.groups.len() {
            self.undo_push();
            let group = self.show.groups.remove(index);
            self.changed();
            self.say(&trf("{} deleted", &[&group.name]));
        }
    }

    pub fn delete_palette(&mut self, index: usize) {
        if index < self.show.palettes.len() {
            self.undo_push();
            let palette = self.show.palettes.remove(index);
            self.changed();
            self.say(&trf("{} deleted", &[&palette.name]));
        }
    }
}
