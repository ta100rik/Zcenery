//! Building blocks in and out of the line-up: an artist as a `.zinger` file, taking in a
//! `.zinger`, `.zong`, `.zcene` or mini .zong, and placing an artist's own fixtures.

use crate::Engine;
use crate::tr;
use crate::trf;
use lc_model::lineup::LineupFile;
use lc_model::{Artist, Interlude};

impl Engine {
    /// Places the artist's own fixture `j` on the venue's stage (patched to the next free
    /// address); the technician moves it where it hangs in Scenery.
    pub fn place_own(&mut self, artist_index: usize, own_index: usize) -> Option<u32> {
        let own = self.artist(artist_index)?.fixtures.get(own_index)?.clone();
        if own.id.is_some_and(|id| self.show.fixture(id).is_some()) {
            return own.id;
        }
        let Some(id) = self.add_fixture(&own.kind, crate::Place::Auto) else {
            self.warn(&trf(
                "{}: this console has no fixture type {}",
                &[&own.name, &own.kind],
            ));
            return None;
        };
        if let Some(fixture) = self
            .show
            .fixtures
            .iter_mut()
            .find(|fixture| fixture.id == id)
        {
            fixture.name.clone_from(&own.name);
        }
        self.show.lineup.artists[artist_index].fixtures[own_index].id = Some(id);
        let address = self
            .show
            .fixture(id)
            .map(|fixture| format!("{}.{}", fixture.universe, fixture.addr))
            .unwrap_or_default();
        self.changed();
        self.say(&trf(
            "{} placed and patched at {}: move it where it hangs in Scenery",
            &[&own.name, &address],
        ));
        Some(id)
    }

    /// Artist `a` as a `.zinger` file: their fixtures without placement (with the types an
    /// other console may lack), their songs, and their default mini .zong.
    #[must_use]
    pub fn artist_out(&self, artist_index: usize) -> Option<LineupFile> {
        let mut artist = self.artist(artist_index)?.clone();
        for own in &mut artist.fixtures {
            own.id = None;
            own.def = self.show.types.get(&own.kind).cloned();
        }
        let lib = self
            .show
            .lineup
            .interludes
            .iter()
            .filter(|interlude_ref| {
                interlude_ref.id.is_some() && interlude_ref.id == artist.interlude_id
            })
            .cloned()
            .collect();
        Some(LineupFile::Artist(artist, lib))
    }

    /// Takes in a building block. A `.zinger` joins the line-up, or with `update` replaces the
    /// artist of that name, keeping where their fixtures are placed and how their groups
    /// merge. A `.zong` goes to artist `a`, a `.zcene` into song `(a, s)`, a mini .zong into
    /// song `(a, s)` when `mini` (else into the library). Returns where it went.
    pub fn block_in(
        &mut self,
        block: LineupFile,
        update: bool,
        artist_index: usize,
        song_index: usize,
        interlude: bool,
    ) -> Option<usize> {
        let lineup = &mut self.show.lineup;
        let song = lineup
            .artists
            .get_mut(artist_index)
            .and_then(|target_artist| target_artist.songs.get_mut(song_index));
        let (result, message) = match block {
            LineupFile::Scene(scene_index) => {
                let Some(song) = song else {
                    self.warn(tr("Pick a song first, then load the scene file into it"));
                    return None;
                };
                let message = format!("{} added to {}", scene_index.name, song.name);
                song.scenes.push(scene_index);
                (song.scenes.len() - 1, message)
            }
            LineupFile::Song(n) => {
                let Some(z) = lineup.artists.get_mut(artist_index) else {
                    self.warn(tr("Pick an artist first"));
                    return None;
                };
                let message = format!("{} added to {}", n.name, z.name);
                z.songs.push(n);
                (z.songs.len() - 1, message)
            }
            LineupFile::Interlude(n) => {
                if let Some(song) = song.filter(|_| interlude) {
                    let message = format!("{} now plays after {}", n.name, song.name);
                    song.out = Some(n);
                    (song_index, message)
                } else {
                    let id = lineup.next_id();
                    let message = format!("{} added to the transitions", n.name);
                    lineup.interludes.push(Interlude { id: Some(id), ..n });
                    (lineup.interludes.len() - 1, message)
                }
            }
            LineupFile::Artist(mut z, lib) => return Some(self.artist_in(&mut z, lib, update)),
        };
        self.say(&message);
        self.changed();
        Some(result)
    }

    fn artist_in(&mut self, artist: &mut Artist, lib: Vec<Interlude>, update: bool) -> usize {
        // Fixture types the console lacks come with the file.
        for own_fixture in &mut artist.fixtures {
            if let Some(default) = own_fixture.def.take()
                && self
                    .show
                    .fixture_type(&own_fixture.kind)
                    .is_none_or(|kind_type| kind_type.name != default.name)
            {
                own_fixture.kind = self.show.add_type(default);
            }
        }
        let lineup = &mut self.show.lineup;
        let mut ids = vec![];
        for interlude_ref in lib {
            let id = lineup.next_id();
            ids.push((interlude_ref.id, id));
            lineup.interludes.push(Interlude {
                id: Some(id),
                ..interlude_ref
            });
        }
        artist.interlude_id = artist
            .interlude_id
            .and_then(|old_id| ids.iter().find(|x| x.0 == Some(old_id)).map(|x| x.1));
        let old = lineup
            .artists
            .iter()
            .position(|other| update && other.name == artist.name);
        let outcome = if let Some(old_index) = old {
            let old_artist = &lineup.artists[old_index];
            for own_fixture in &mut artist.fixtures {
                own_fixture.id = old_artist
                    .fixtures
                    .iter()
                    .find(|old_own| {
                        old_own.name == own_fixture.name && old_own.kind == own_fixture.kind
                    })
                    .and_then(|old_own| old_own.id);
            }
            for group in &mut artist.groups {
                if let Some(og) = old_artist.groups.iter().find(|y| y.name == group.name) {
                    group.merge.clone_from(&og.merge);
                }
            }
            artist.slot.clone_from(&old_artist.slot);
            if artist.interlude_id.is_none() {
                artist.interlude_id = old_artist.interlude_id;
            }
            lineup.artists[old_index] = artist.clone();
            (
                old_index,
                format!(
                    "{} updated from file: placement and merges kept",
                    artist.name
                ),
            )
        } else {
            lineup.artists.push(artist.clone());
            let message = format!(
                "{} is on the line-up: place their own fixtures and merge their groups",
                artist.name
            );
            (lineup.artists.len() - 1, message)
        };
        let (result, message) = outcome;
        self.say(&message);
        self.changed();
        result
    }
}
