//! Storing, editing, updating, copying and pasting the scenes of a song (D113, D121).

use super::lineup::{Layer, SceneEdit};
use crate::Engine;
use crate::tr;
use crate::trf;
use lc_model::{Artist, Attribute, Effect, Scene};

impl Engine {
    pub(crate) fn artist(&self, artist_index: usize) -> Option<&Artist> {
        self.show.lineup.artists.get(artist_index)
    }

    /// The programmer lights something, so there is a scene to store.
    #[must_use]
    pub fn has_look(&self) -> bool {
        !self.programmer.values.is_empty()
            || self.programmer.parts.iter().any(|part| part.fx.is_some())
    }

    /// Store scene: the programmer becomes a new scene at the end of song `s` of artist `a`.
    pub fn scene_store(&mut self, artist_index: usize, song_index: usize) -> Option<usize> {
        if !self.has_look() {
            self.warn(tr(
                "The programmer is empty: set colours, positions or effects first",
            ));
            return None;
        }
        self.scene_add(artist_index, song_index)
    }

    /// Edit a scene (D113): the scene goes in the programmer and, unless blind (D126), the
    /// line-up lets go of the stage, so it shows only this scene; build it with Groups, Colour,
    /// Position and Effects, then [`Self::scene_done`]. `c: None` makes a new scene.
    pub fn scene_edit(
        &mut self,
        artist_index: usize,
        song_index: usize,
        scene_index: Option<usize>,
    ) {
        let Some(song) = self
            .artist(artist_index)
            .and_then(|z| z.songs.get(song_index))
        else {
            return;
        };
        let what = scene_index.map_or_else(
            || format!("Scene {}", song.scenes.len() + 1),
            |scene_index| {
                song.scenes
                    .get(scene_index)
                    .map_or_else(String::new, |scene| scene.name.clone())
            },
        );
        let song = song.name.clone();
        if !self.output.blind {
            self.lineup.play = None;
            self.lineup.layer = Layer::default();
        }
        self.undo_push();
        self.programmer.values.clear();
        self.programmer.parts.clear();
        self.programmer.selection.clear();
        if let Some(scene_index) = scene_index {
            self.scene_load(artist_index, song_index, scene_index);
        }
        self.specials.being_edited = scene_index
            .and_then(|scene_index| self.scene(artist_index, song_index, scene_index))
            .map(|scene| scene.specials.clone())
            .unwrap_or_default();
        self.specials.hits.clear();
        self.lineup.editing = Some(SceneEdit {
            artist: artist_index,
            song: song_index,
            scene: scene_index,
        });
        self.say(&trf(
            "Editing {} of {}: pick lights, give them a look, then save",
            &[&what, &song],
        ));
    }

    /// Lights that get a colour in the scene being edited also go on, or the colour would not
    /// show: at full, unless their brightness is set already (Off stays off) or an effect
    /// makes it.
    pub fn light_coloured(&mut self, ids: &[u32]) {
        let lit_by_effects: Vec<u32> = self
            .programmer
            .parts
            .iter()
            .filter_map(|part| part.fx.as_ref())
            .filter(|effect| effect.attributes().contains(&Attribute::Dim))
            .flat_map(|effect| effect.ids.iter().copied())
            .collect();
        for id in ids.iter().filter(|id| !lit_by_effects.contains(id)) {
            if let Some(values) = self.programmer.values.get_mut(id)
                && values.hue.is_some()
                && values.dim.is_none()
            {
                values.dim = Some(100.0);
            }
        }
    }

    /// "Scene 2 · Song 1 · Artist 1" for the scene being edited.
    #[must_use]
    pub fn edit_name(&self, edit: SceneEdit) -> String {
        let Some(z) = self.artist(edit.artist) else {
            return String::new();
        };
        let Some(song) = z.songs.get(edit.song) else {
            return String::new();
        };
        let scene_name = edit.scene.map_or_else(
            || format!("New scene {}", song.scenes.len() + 1),
            |scene_index| {
                song.scenes
                    .get(scene_index)
                    .map_or_else(String::new, |found| found.name.clone())
            },
        );
        format!("{scene_name} · {} · {}", song.name, z.name)
    }

    /// Ends editing: `keep` stores the programmer in the scene (the full picture: what is
    /// not lit stays dark, so an empty programmer is a dark scene), else nothing changes.
    /// The programmer is empty after. Gives the scene's number when it was kept.
    pub fn scene_done(&mut self, keep: bool) -> Option<usize> {
        let edit = self.lineup.editing.take()?;
        let specials = std::mem::take(&mut self.specials.being_edited);
        self.specials.hits.clear();
        let result_scene = if keep {
            let stored = match edit.scene {
                Some(scene_index) => {
                    self.scene_update(edit.artist, edit.song, scene_index);
                    Some(scene_index)
                }
                None => self.scene_add(edit.artist, edit.song),
            };
            if let Some(x) =
                stored.and_then(|scene_index| self.scene_mut(edit.artist, edit.song, scene_index))
            {
                x.specials = specials;
            }
            stored
        } else {
            self.say(tr("Editing stopped: the scene stays as it was"));
            None
        };
        self.programmer.values.clear();
        self.programmer.parts.clear();
        self.programmer.selection.clear();
        result_scene
    }

    fn scene_add(&mut self, artist_index: usize, song_index: usize) -> Option<usize> {
        let count = self
            .artist(artist_index)?
            .songs
            .get(song_index)?
            .scenes
            .len();
        let scene = self.scene_of(self.artist(artist_index), &format!("Scene {}", count + 1));
        let how = if scene.group_values.is_empty() {
            "by fixture".to_owned()
        } else {
            let groups: Vec<&str> = scene.group_values.keys().map(String::as_str).collect();
            format!("by group ({})", groups.join(", "))
        };
        let song = self.show.lineup.artists[artist_index]
            .songs
            .get_mut(song_index)?;
        let name = scene.name.clone();
        song.scenes.push(scene);
        let message = format!("{name} stored in {}: {how}", song.name);
        self.last_store = format!("{name} in {}", song.name);
        self.stores += 1;
        self.changed();
        self.say(&message);
        Some(count)
    }

    /// Update scene `c` from the programmer.
    pub fn scene_update(&mut self, artist_index: usize, song_index: usize, scene_index: usize) {
        let Some(old) = self.scene(artist_index, song_index, scene_index).cloned() else {
            return;
        };
        let fresh = self.scene_of(self.artist(artist_index), &old.name);
        if let Some(x) = self.scene_mut(artist_index, song_index, scene_index) {
            x.group_values = fresh.group_values;
            x.fixture_values = fresh.fixture_values;
            x.fx = fresh.fx;
        }
        let song = self
            .artist(artist_index)
            .and_then(|z| z.songs.get(song_index))
            .map(|song| song.name.clone())
            .unwrap_or_default();
        self.last_store = format!("{} in {song}", old.name);
        self.stores += 1;
        self.changed();
        self.say(&trf("{} updated from the programmer", &[&old.name]));
    }

    /// Puts scene `c` in the programmer, to change it (then Update).
    pub fn scene_load(&mut self, artist_index: usize, song_index: usize, scene_index: usize) {
        self.undo_push();
        if let Some(name) = self.scene_put(artist_index, song_index, scene_index) {
            self.say(&trf(
                "{} is in the programmer: change it, then Update scene",
                &[&name],
            ));
        }
    }

    /// Puts scene `c` in the programmer, without an undo step; gives its name.
    pub(crate) fn scene_put(
        &mut self,
        artist_index: usize,
        song_index: usize,
        scene_index: usize,
    ) -> Option<String> {
        let scene = self.scene(artist_index, song_index, scene_index).cloned()?;
        let artist = self.artist(artist_index).cloned();
        self.programmer.values = self.scene_values(&scene, artist.as_ref());
        self.programmer.parts.clear();
        for effect in self.scene_effects(&scene, artist.as_ref()) {
            let part_index = self.claim(&effect.ids);
            let ids = self.programmer.parts[part_index].ids.clone();
            self.programmer.parts[part_index].effect = effect.plain_name();
            self.programmer.parts[part_index].fx = Some(Effect { ids, ..effect });
        }
        self.programmer.selection = self.programmer.values.keys().copied().collect();
        Some(scene.name)
    }

    /// Copy scene `c` of song `s` of artist `a`, to paste into any song (D121).
    pub fn scene_copy(&mut self, artist_index: usize, song_index: usize, scene_index: usize) {
        if let Some(sc) = self.scene(artist_index, song_index, scene_index).cloned() {
            self.say(&trf("{} copied: paste it into any song", &[&sc.name]));
            self.lineup.copied_scene = Some(sc);
        }
    }

    /// Paste the copied scene at the end of song `s` of artist `a`; its number.
    pub fn scene_paste(&mut self, artist_index: usize, song_index: usize) -> Option<usize> {
        let scene = self.lineup.copied_scene.clone()?;
        let song = self
            .show
            .lineup
            .artists
            .get_mut(artist_index)?
            .songs
            .get_mut(song_index)?;
        if song.scenes.len() >= lc_model::MAX_SCENES {
            self.warn(tr("This song is full"));
            return None;
        }
        song.scenes.push(scene);
        let (count, message) = (
            song.scenes.len() - 1,
            format!("Scene pasted into {}", song.name),
        );
        self.changed();
        self.say(&message);
        Some(count)
    }

    #[must_use]
    pub fn scene(
        &self,
        artist_index: usize,
        song_index: usize,
        scene_index: usize,
    ) -> Option<&Scene> {
        self.artist(artist_index)?
            .songs
            .get(song_index)?
            .scenes
            .get(scene_index)
    }

    pub(crate) fn scene_mut(
        &mut self,
        artist_index: usize,
        song_index: usize,
        scene_index: usize,
    ) -> Option<&mut Scene> {
        self.show
            .lineup
            .artists
            .get_mut(artist_index)?
            .songs
            .get_mut(song_index)?
            .scenes
            .get_mut(scene_index)
    }
}
