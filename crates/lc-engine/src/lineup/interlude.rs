//! Mini .zongs (interludes): finding one in the library or in a song, adding scenes to it,
//! and giving a song its own copy.

use super::lineup::InterludeAt;
use crate::Engine;
use crate::tr;
use crate::trf;
use lc_model::{Interlude, Scene};

impl Engine {
    /// A mini .zong, in the library or in a song.
    #[must_use]
    pub fn interlude(&self, at: InterludeAt) -> Option<&Interlude> {
        match at {
            InterludeAt::Lib(id) => self
                .show
                .lineup
                .interludes
                .iter()
                .find(|interlude| interlude.id == Some(id)),
            InterludeAt::Song(artist_index, song_index) => self
                .artist(artist_index)?
                .songs
                .get(song_index)?
                .out
                .as_ref(),
        }
    }

    pub fn interlude_mut(&mut self, at: InterludeAt) -> Option<&mut Interlude> {
        let lineup = &mut self.show.lineup;
        match at {
            InterludeAt::Lib(id) => lineup
                .interludes
                .iter_mut()
                .find(|interlude| interlude.id == Some(id)),
            InterludeAt::Song(artist_index, song_index) => lineup
                .artists
                .get_mut(artist_index)?
                .songs
                .get_mut(song_index)?
                .out
                .as_mut(),
        }
    }

    /// The programmer becomes the next scene of a mini .zong (fade 1 s, hold 1 s).
    pub fn interlude_add(&mut self, at: InterludeAt) {
        if !self.has_look() {
            return self.warn(tr("The programmer is empty: set the look first"));
        }
        let interlude_ref = match at {
            InterludeAt::Song(artist_index, _) => self.artist(artist_index).cloned(),
            InterludeAt::Lib(_) => None,
        };
        let Some(n) = self.interlude(at).map(|interlude| interlude.scenes.len()) else {
            return;
        };
        let scene = Scene {
            fade: 1.0,
            hold: 1.0,
            ..self.scene_of(interlude_ref.as_ref(), &format!("Scene {}", n + 1))
        };
        let name = scene.name.clone();
        if let Some(interlude) = self.interlude_mut(at) {
            interlude.scenes.push(scene);
            let message = format!("{name} added to {}", interlude.name);
            self.changed();
            self.say(&message);
        }
    }

    /// Song `s` of artist `a` gets its own copy of its mini .zong (or a new empty one).
    pub fn interlude_own(&mut self, artist_index: usize, song_index: usize) {
        let lineup = &self.show.lineup;
        let Some(song) = self
            .artist(artist_index)
            .and_then(|z| z.songs.get(song_index))
        else {
            return;
        };
        let message = lineup.out_of(artist_index, song_index).map_or_else(
            || Interlude {
                name: format!("After {}", song.name),
                is_interlude: true,
                ..Interlude::default()
            },
            Interlude::copy,
        );
        let name = song.name.clone();
        self.show.lineup.artists[artist_index].songs[song_index].out = Some(message);
        self.changed();
        self.say(&trf("{} has its own transition now", &[&name]));
    }
}
