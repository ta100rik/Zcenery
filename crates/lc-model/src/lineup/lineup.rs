//! The line-up: the artists on this stage and the interludes between them.

use super::{num, short, some};
use crate::{
    Artist, Interlude, MAX_ARTISTS, MAX_SCENES, MAX_SONGS, Scene, Song, Trigger, clock_text,
    parse_clock,
};

use serde::{Deserialize, Serialize};

/// The line-up of a `.zhow`: its artists and the library of mini .zongs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lineup {
    #[serde(default)]
    pub name: String,
    #[serde(rename = "zingers", default, deserialize_with = "some")]
    pub artists: Vec<Artist>,
    #[serde(rename = "trans", default, deserialize_with = "some")]
    pub interludes: Vec<Interlude>,
    /// Parts a newer Zcenery wrote that this one doesn't know: kept as they are, so
    /// saving here doesn't lose them.
    #[serde(flatten)]
    pub extra: crate::Extra,
}

impl Lineup {
    /// Finds `q` in the names of artists, songs and scenes (D133), case-insensitive, in
    /// running order: `(artist, song, scene)`, with `None` below the level that matched.
    #[must_use]
    pub fn find(&self, query: &str) -> Vec<(usize, Option<usize>, Option<usize>)> {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return vec![];
        }
        let hit = |n: &str| n.to_lowercase().contains(&query);
        let mut out = vec![];
        for (artist_index, z) in self.artists.iter().enumerate() {
            if hit(&z.name) {
                out.push((artist_index, None, None));
            }
            for (song_index, song) in z.songs.iter().enumerate() {
                if hit(&song.name) {
                    out.push((artist_index, Some(song_index), None));
                }
                for (scene_index, sc) in song.scenes.iter().enumerate() {
                    if hit(&sc.name) {
                        out.push((artist_index, Some(song_index), Some(scene_index)));
                    }
                }
            }
        }
        out
    }

    /// Every scene: in the songs, in each song's own transition and in the transitions.
    pub fn scenes_mut(&mut self) -> impl Iterator<Item = &mut Scene> {
        let songs = self.artists.iter_mut().flat_map(|z| z.songs.iter_mut());
        songs
            .flat_map(|song| {
                let out = song
                    .out
                    .iter_mut()
                    .flat_map(|interlude| interlude.scenes.iter_mut());
                song.scenes.iter_mut().chain(out)
            })
            .chain(
                self.interludes
                    .iter_mut()
                    .flat_map(|interlude| interlude.scenes.iter_mut()),
            )
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.artists.is_empty() && self.interludes.is_empty()
    }

    /// Every line-up starts as the venue with one artist playing one song (D109): a show
    /// without artists gets "Artist 1" with "Song 1" at 20:00.
    pub fn ensure_start(&mut self, venue: &str) {
        if self.name.is_empty() {
            self.name = venue.into();
        }
        if self.artists.is_empty() {
            self.add_artist(0.0);
        }
    }

    /// A new artist with one song, starting at `at` (seconds after midnight); its index.
    pub fn add_artist(&mut self, at: f64) -> usize {
        let mut z = Artist::new(&format!("Artist {}", self.artists.len() + 1));
        z.slot = clock_text(at);
        z.interlude_id = self.interludes.first().and_then(|interlude| interlude.id);
        z.songs.push(Song::new("Song 1"));
        self.artists.push(z);
        self.artists.len() - 1
    }

    /// A new song at the end of artist `a`'s set; its index.
    pub fn add_song(&mut self, artist_index: usize) -> Option<usize> {
        let z = self.artists.get_mut(artist_index)?;
        z.songs
            .push(Song::new(&format!("Song {}", z.songs.len() + 1)));
        Some(z.songs.len() - 1)
    }

    /// The mini .zong after song `s` of artist `a`: its own, or the artist's default.
    #[must_use]
    pub fn out_of(&self, artist_index: usize, song_index: usize) -> Option<&Interlude> {
        let z = self.artists.get(artist_index)?;
        z.songs
            .get(song_index)
            .and_then(|song| song.out.as_ref())
            .or_else(|| {
                self.interludes
                    .iter()
                    .find(|interlude| interlude.id.is_some() && interlude.id == z.interlude_id)
            })
    }

    /// A free id in the library.
    #[must_use]
    pub fn next_id(&self) -> u32 {
        self.interludes
            .iter()
            .filter_map(|interlude| interlude.id)
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Keeps what makes sense: numbers in range, names short, lists not too long.
    pub fn clean(&mut self) {
        self.name = short(&self.name, 40);
        self.artists.truncate(MAX_ARTISTS);
        let mut seen = vec![];
        self.interludes.retain(|interlude| {
            interlude.id.is_some_and(|id| !seen.contains(&id)) && {
                seen.extend(interlude.id);
                true
            }
        });
        for interlude in &mut self.interludes {
            clean_interlude(interlude);
        }
        for z in &mut self.artists {
            z.name = short(&z.name, 30);
            if parse_clock(&z.slot).is_none() {
                z.slot.clear();
            }
            z.interlude_id = z.interlude_id.filter(|id| seen.contains(id));
            z.fixtures.truncate(200);
            z.groups.truncate(30);
            z.songs.truncate(MAX_SONGS);
            for song in &mut z.songs {
                song.name = short(&song.name, 40);
                song.bpm = num(song.bpm, 120.0).clamp(30.0, 300.0);
                song.len = num(song.len, 180.0).clamp(10.0, 3600.0);
                song.scenes.truncate(MAX_SCENES);
                song.scenes.iter_mut().for_each(clean_scene);
                if let Some(interlude) = &mut song.out {
                    interlude.id = None;
                    clean_interlude(interlude);
                }
            }
        }
    }
}

pub(super) fn clean_interlude(interlude: &mut Interlude) {
    interlude.name = short(&interlude.name, 30);
    interlude.is_interlude = true;
    interlude.scenes.truncate(MAX_SCENES);
    interlude.scenes.iter_mut().for_each(clean_scene);
}

pub(super) fn clean_scene(z: &mut Scene) {
    z.name = short(&z.name, 40);
    z.at = num(z.at, 0.0).max(0.0);
    z.fade = num(z.fade, 2.0).clamp(0.0, 60.0);
    z.hold = num(z.hold, 0.0).clamp(0.0, 600.0);
    if z.trig == Trigger::Bar {
        z.at = z.at.max(1.0);
    }
    z.fx.retain(|x| {
        [x.fx.rate, x.fx.size, x.fx.spread]
            .into_iter()
            .all(f64::is_finite)
    });
    for x in &mut z.fx {
        x.fx = x.fx.clone().cleaned();
    }
}

#[cfg(test)]
#[path = "../../tests/lineup/lineup.rs"]
mod tests;
