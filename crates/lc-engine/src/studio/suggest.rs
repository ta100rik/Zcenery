//! Suggested starter scenes (D215, Zyad picked it): Studio proposes a first scene for a song
//! from its BPM and energy; it is an ordinary scene afterwards, to keep, change or take out.
//!
//! The scene is stored per group, so it works in any venue: each group that holds only
//! fixtures no smaller group took gets one look. Movers get colour, a tilt and a zoom; colour
//! fixtures get the song's palette; a group with "front" in its name gets a warm key light;
//! fixtures without colour or movement (hazers, strobes, blinders) and lasers are left alone.

use lc_model::{Artist, Attribute, Effect, PartialLook, Scene, SceneEffect, Shape, Trigger};

use crate::{Engine, tr, trf, tx};

/// How hard a song goes; picked from its BPM, the user can change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Energy {
    Calm,
    Medium,
    High,
}

impl Energy {
    pub const ALL: [Self; 3] = [Self::Calm, Self::Medium, Self::High];

    /// Under 100 BPM calm, 100 to 124 medium, 125 and up high.
    #[must_use]
    pub fn of_bpm(bpm: f64) -> Self {
        if bpm < 100.0 {
            Self::Calm
        } else if bpm < 125.0 {
            Self::Medium
        } else {
            Self::High
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        tr(match self {
            Self::Calm => tx("Calm"),
            Self::Medium => tx("Medium"),
            Self::High => tx("High"),
        })
    }

    /// Brightness, mover tilt, zoom and fade.
    const fn look(self) -> (f64, f64, f64, f64) {
        match self {
            Self::Calm => (55.0, 15.0, 40.0, 3.0),
            Self::Medium => (80.0, 30.0, 25.0, 1.5),
            Self::High => (100.0, 45.0, 10.0, 0.5),
        }
    }

    /// Two palettes of two colours (hue, saturation); songs take turns.
    const fn palettes(self) -> [[(f64, f64); 2]; 2] {
        match self {
            Self::Calm => [
                [(220.0, 100.0), (30.0, 90.0)],
                [(270.0, 80.0), (190.0, 60.0)],
            ],
            Self::Medium => [
                [(320.0, 100.0), (190.0, 100.0)],
                [(280.0, 100.0), (30.0, 100.0)],
            ],
            Self::High => [[(0.0, 100.0), (0.0, 0.0)], [(200.0, 100.0), (330.0, 100.0)]],
        }
    }
}

/// What a group's fixtures can do.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Mover,
    Front,
    Colour,
}

impl Engine {
    /// A starter scene for song `song` of artist `artist` at `energy`; None when the song is
    /// not there or no group has fixtures with colour or movement.
    #[must_use]
    pub fn suggest_scene(
        &self,
        artist_index: usize,
        song_index: usize,
        energy: Energy,
    ) -> Option<Scene> {
        let artist = self.artist(artist_index)?;
        let song = artist.songs.get(song_index)?;
        let (dim, tilt, zoom, fade) = energy.look();
        let palette = energy.palettes()[song_index % 2];
        let mut scene = Scene {
            name: trf("Start: {}", &[&energy.name()]),
            trig: Trigger::Go,
            fade,
            ..Scene::default()
        };
        let mut colour = 0;
        let mut movers = Vec::new();
        for (name, role) in self.suggest_groups(artist) {
            let look = match role {
                Role::Front => PartialLook {
                    dim: Some((dim * 0.8).round()),
                    hue: Some(30.0),
                    sat: Some(15.0),
                    ..PartialLook::default()
                },
                Role::Colour | Role::Mover => {
                    let (hue, sat) = palette[colour % 2];
                    colour += 1;
                    let mut look = PartialLook {
                        dim: Some(dim),
                        hue: Some(hue),
                        sat: Some(sat),
                        ..PartialLook::default()
                    };
                    if role == Role::Mover {
                        look.pan = Some(0.0);
                        look.tilt = Some(tilt);
                        look.zoom = Some(zoom);
                        movers.push(name.clone());
                    }
                    look
                }
            };
            scene.group_values.insert(name, look);
        }
        if scene.group_values.is_empty() {
            return None;
        }
        // High energy: the movers sweep, one pass every two bars of the song.
        if energy == Energy::High
            && let Some(group) = movers.first()
        {
            scene.fx.push(SceneEffect {
                grp: Some(group.clone()),
                ids: vec![],
                fx: Effect {
                    attr: Attribute::Pan,
                    shape: Shape::Sine,
                    rate: song.bpm.max(30.0) / 60.0 / 8.0,
                    size: 30.0,
                    spread: 45.0,
                    base: None,
                    with: None,
                    ids: vec![],
                    grp: group.clone(),
                    beats: None,
                    own_beat: None,
                    steps: vec![],
                    fade: 0.0,
                    order: lc_model::Order::default(),
                },
            });
        }
        Some(scene)
    }

    /// Groups to light, smallest first, each only when none of its fixtures is taken yet.
    fn suggest_groups(&self, artist: &Artist) -> Vec<(String, Role)> {
        let mut groups: Vec<(String, Vec<u32>)> = self
            .artist_group_names(Some(artist))
            .into_iter()
            .map(|name| {
                let ids = self.group_fixture_ids(&name, Some(artist));
                (name, ids)
            })
            .filter(|(_, ids)| !ids.is_empty())
            .collect();
        // Smallest first; of two the same size, the operator's own group wins, so a scene
        // says "Back pars" and not the automatic "Front pars" for the same fixtures.
        groups.sort_by_key(|(name, ids)| (ids.len(), !self.is_own_group(name, Some(artist))));
        let mut taken: Vec<u32> = Vec::new();
        let mut out = Vec::new();
        for (name, ids) in groups {
            if ids.iter().any(|id| taken.contains(id)) {
                continue;
            }
            let types: Vec<_> = ids
                .iter()
                .filter_map(|id| self.show.fixture(*id))
                .filter_map(|fixture| self.show.fixture_type(&fixture.kind))
                .collect();
            // Lasers stay off in a suggestion: where they point is for a person to decide.
            let laser = ids
                .iter()
                .filter_map(|id| self.show.fixture(*id))
                .any(|fixture| fixture.kind.contains("laser"))
                || types.iter().any(|kind| {
                    kind.look
                        .as_deref()
                        .is_some_and(|look| look.contains("laser"))
                        || kind.name.to_lowercase().contains("laser")
                });
            if laser {
                continue;
            }
            let role = if types.iter().any(|kind| kind.pan_tilt) {
                Role::Mover
            } else if !types.iter().any(|kind| kind.col) {
                continue;
            } else if name.to_lowercase().contains("front") {
                Role::Front
            } else {
                Role::Colour
            };
            taken.extend(ids);
            out.push((name, role));
        }
        out
    }

    /// Adds the suggested scene at the end of a song; returns its index.
    pub fn add_suggested(
        &mut self,
        artist_index: usize,
        song_index: usize,
        energy: Energy,
    ) -> Option<usize> {
        let Some(scene) = self.suggest_scene(artist_index, song_index, energy) else {
            self.warn(tr(
                "Nothing to suggest: no group has fixtures with colour or movement",
            ));
            return None;
        };
        let before = self.show.lineup.clone();
        let song = self
            .show
            .lineup
            .artists
            .get_mut(artist_index)?
            .songs
            .get_mut(song_index)?;
        song.scenes.push(scene);
        let index = song.scenes.len() - 1;
        let name = song.name.clone();
        self.undo_push_lineup(before);
        self.changed();
        self.say(&trf(
            "Suggested a starting scene for {}: keep it, change it, or take it out",
            &[&name],
        ));
        Some(index)
    }

    /// A suggested scene, at the energy of its BPM, for every song without scenes; returns
    /// how many songs got one.
    pub fn suggest_missing(&mut self) -> usize {
        let before = self.show.lineup.clone();
        let mut done = 0;
        for artist_index in 0..self.show.lineup.artists.len() {
            for song_index in 0..self.show.lineup.artists[artist_index].songs.len() {
                let song = &self.show.lineup.artists[artist_index].songs[song_index];
                if !song.scenes.is_empty() {
                    continue;
                }
                let energy = Energy::of_bpm(song.bpm);
                if let Some(scene) = self.suggest_scene(artist_index, song_index, energy) {
                    self.show.lineup.artists[artist_index].songs[song_index]
                        .scenes
                        .push(scene);
                    done += 1;
                }
            }
        }
        if done > 0 {
            self.undo_push_lineup(before);
            self.changed();
        }
        self.say(&trf(
            "Suggested a starting scene for {} songs without scenes",
            &[&done],
        ));
        done
    }
}

#[cfg(test)]
#[path = "../../tests/studio/suggest.rs"]
mod tests;
