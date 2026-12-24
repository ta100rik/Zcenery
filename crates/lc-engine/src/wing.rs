//! The wing plays scenes (D119): every fader is a scene of the current song, then the
//! playing scene's specials (D160). Go fires it (the full picture, with its fade), Flash
//! holds it at full on top, the fader brings it in on top at that level. The master strip's keys go to the next or previous song.

use crate::tr;
use crate::trf;
use lc_model::Scene;

use crate::{Engine, Phase, Run, STRIPS};

/// The wing (D119): its page, the song its scene faders belong to, those faders and the playing scene's level.
#[derive(Default)]
pub struct Wing {
    /// The page of scene strips on the wing (11 scenes a page).
    pub page: usize,
    /// The song the scene faders belong to, and each scene's fader (D119).
    pub(crate) song: Option<(usize, usize)>,
    pub(crate) scene_faders: Vec<Run>,
    /// Level of the scene that plays, set by its own fader (D142): Go puts it at full.
    pub(crate) playing_level: f64,
}

impl Engine {
    /// The song the wing plays: the one that plays, else the one picked in the line-up.
    #[must_use]
    pub fn wing_song(&self) -> Option<(usize, usize)> {
        let song = self
            .lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song))
            .map(|play| (play.artist, play.song))
            .or(self.lineup.cued_song)?;
        self.show.lineup.artists.get(song.0)?.songs.get(song.1)?;
        Some(song)
    }

    /// The scenes on the wing, in order.
    #[must_use]
    pub fn wing_scenes(&self) -> &[Scene] {
        self.wing_song()
            .and_then(|(artist_index, song_index)| {
                self.show.lineup.artists[artist_index].songs.get(song_index)
            })
            .map_or(&[], |artist| artist.scenes.as_slice())
    }

    /// How many pages of faders the current song's scenes and the playing scene's specials
    /// (D160) fill (at least one).
    #[must_use]
    pub fn wing_pages(&self) -> usize {
        (self.wing_scenes().len() + self.wing_specials().len())
            .div_ceil(STRIPS)
            .max(1)
    }

    /// The page keys: the next (`d` = 1) or previous (-1) page of scene faders, round.
    pub fn wing_turn(&mut self, direction: i64) {
        let pages = i64::try_from(self.wing_pages()).unwrap_or(1);
        let page = i64::try_from(self.wing.page).unwrap_or(0);
        self.wing.page = usize::try_from((page + direction).rem_euclid(pages)).unwrap_or(0);
        self.say(&trf("Page {}", &[&(self.wing.page + 1)]));
    }

    /// Picks the song for the wing without playing it.
    pub fn cue_song(&mut self, artist: usize, song: usize) {
        self.lineup.cued_song = Some((artist, song));
        self.wing_check();
    }

    /// A new song on the wing: every scene fader starts at 0.
    pub(crate) fn wing_check(&mut self) {
        let now = self.wing_song();
        if now != self.wing.song {
            self.wing.song = now;
            self.wing.scene_faders.clear();
            self.wing.page = 0;
        }
    }

    fn scene_run(&mut self, index: usize) -> &mut Run {
        if self.wing.scene_faders.len() <= index {
            self.wing.scene_faders.resize(index + 1, Run::default());
        }
        &mut self.wing.scene_faders[index]
    }

    /// The wing's scene that plays now, if any.
    fn wing_playing(&self) -> Option<usize> {
        let play = self.lineup.play.as_ref()?;
        (Some((play.artist, play.song)) == self.wing_song()).then_some(play.scene)?
    }

    /// Level of scene `k`'s fader (flash counts as full). The scene that plays sits at its
    /// own level (D142): full after Go, down to 0 with its fader.
    #[must_use]
    pub fn scene_level(&self, index: usize) -> f64 {
        let run = self
            .wing
            .scene_faders
            .get(index)
            .map_or(0.0, Run::effective_level);
        if self.wing_playing() == Some(index) {
            run.max(self.wing.playing_level)
        } else {
            run
        }
    }

    /// Go on scene `k`: plays it now (starting its song when another one plays).
    pub fn scene_go(&mut self, index: usize) {
        let Some((artist_index, song_index)) = self.wing_song() else {
            return self.warn(tr("Pick a song in the line-up first"));
        };
        let Some(name) = self
            .scene(artist_index, song_index, index)
            .map(|scene| scene.name.clone())
        else {
            return;
        };
        let playing = self.lineup.play.as_ref().is_some_and(|play| {
            matches!(play.phase, Phase::Song)
                && (play.artist, play.song) == (artist_index, song_index)
        });
        if !playing {
            self.song_start(artist_index, song_index);
        }
        let now = self.now;
        self.scene_fire(index, now);
        self.say(&trf("Scene {}: {}", &[&(index + 1), &name]));
    }

    /// Scene `k`'s fader moved to `v` (0..1).
    pub fn scene_fader(&mut self, index: usize, level: f64) {
        if self.wing_playing() == Some(index) {
            self.wing.playing_level = level.clamp(0.0, 1.0);
            return;
        }
        let now = self.now;
        let fader = self.scene_run(index);
        if fader.level <= 0.0 {
            fader.act = now;
        }
        fader.level = level.clamp(0.0, 1.0);
    }

    /// True while scene `k`'s Flash key is held.
    #[must_use]
    pub fn scene_flashing(&self, index: usize) -> bool {
        self.wing
            .scene_faders
            .get(index)
            .is_some_and(|fader| fader.flash)
    }

    /// Scene `k`'s Flash key held (`down`) or let go.
    pub fn scene_flash(&mut self, index: usize, down: bool) {
        let now = self.now;
        let fader = self.scene_run(index);
        if down && !fader.flash {
            fader.act = now;
        }
        fader.flash = down;
    }

    /// The scenes raised on the wing, for the tick: (level, when, scene).
    pub(crate) fn wing_live(&self) -> Vec<(f64, f64, Scene)> {
        self.wing_scenes()
            .iter()
            .enumerate()
            .filter_map(|(index, scene)| {
                let fader = self.wing.scene_faders.get(index)?;
                (fader.effective_level() > 0.0)
                    .then(|| (fader.effective_level(), fader.act, scene.clone()))
            })
            .collect()
    }

    /// The master strip's Go: the next song (from the picked song when nothing plays).
    pub fn wing_next(&mut self) {
        let (artist, song) = self.wing_song().unwrap_or((0, 0));
        if self.lineup.play.is_some() {
            self.next_song(artist, song);
        } else {
            self.song_start(artist, song);
        }
        self.wing_check();
    }

    /// The master strip's Back: the song before (the last of the artist before).
    pub fn wing_prev(&mut self) {
        let Some((artist_index, song_index)) = self.wing_song() else {
            return;
        };
        let lineup = &self.show.lineup;
        let before = if song_index > 0 {
            Some((artist_index, song_index - 1))
        } else {
            (0..artist_index)
                .rev()
                .find(|artist| !lineup.artists[*artist].songs.is_empty())
                .map(|artist| (artist, lineup.artists[artist].songs.len() - 1))
        };
        match before {
            Some((artist_index, song_index)) => self.song_start(artist_index, song_index),
            None => self.warn(tr("This is the first song of the night")),
        }
        self.wing_check();
    }

    /// Store on the wing: the programmer into scene `k` of the current song, or as a new
    /// scene at its end when `k` is past the last one.
    pub fn scene_store_at(&mut self, index: usize) {
        let Some((artist_index, song_index)) = self.wing_song() else {
            return self.warn(tr("Pick a song in the line-up first, then Store"));
        };
        if index < self.wing_scenes().len() {
            self.scene_update(artist_index, song_index, index);
        } else {
            self.scene_store(artist_index, song_index);
        }
        self.programmer.values.clear();
        self.programmer.parts.clear();
    }

    /// Update: the programmer into the scene that plays now.
    pub fn scene_update_now(&mut self) {
        let Some(play) = self
            .lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song))
        else {
            return self.warn(tr("Update: play a scene first, then Update stores into it"));
        };
        let (artist, song, scene_slot) = (play.artist, play.song, play.scene);
        let Some(scene) = scene_slot else {
            return self.warn(tr("Update: play a scene first, then Update stores into it"));
        };
        if self.programmer.values.is_empty() && self.programmer.parts.is_empty() {
            return self.warn(tr("Programmer is empty: change values first, then Update"));
        }
        self.scene_update(artist, song, scene);
        self.programmer.values.clear();
        self.programmer.parts.clear();
    }

    /// Delete on the wing: scene `k` of the current song goes.
    pub fn scene_delete(&mut self, index: usize) {
        let Some((artist_index, song_index)) = self.wing_song() else {
            return self.warn(tr("Pick a song in the line-up first"));
        };
        let song = &mut self.show.lineup.artists[artist_index].songs[song_index];
        if index >= song.scenes.len() {
            return self.warn(&trf("This song has no scene {}", &[&(index + 1)]));
        }
        let name = song.scenes.remove(index).name;
        self.wing.scene_faders.clear();
        if let Some(play) = self
            .lineup
            .play
            .as_mut()
            .filter(|play| (play.artist, play.song) == (artist_index, song_index))
        {
            play.scene = play
                .scene
                .filter(|scene| *scene < index)
                .or(play.scene.and_then(|scene| scene.checked_sub(1)));
        }
        self.changed();
        self.warn(&trf("{} deleted", &[&name]));
    }
}

/// What is in a scene, to draw as icons on its tile, line-up row and the Now panel (D123):
/// its colours, whether it moves or zooms, its effects, and where on stage it shines (D125).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneSummary {
    /// The colours it sets as (hue, saturation), most used first, at most four.
    pub colours: Vec<(f64, f64)>,
    /// Pan or tilt.
    pub moves: bool,
    pub zoom: bool,
    /// How many effects run in it.
    pub fx: usize,
    /// Every fixture of the rig, lit or not, for the stage picture.
    pub rig: Vec<RigDot>,
}

/// One fixture on the stage picture (D125): where it hangs in metres (x across, y up from the
/// floor, z towards the audience), and its colour as (hue, saturation) when the scene lights it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigDot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub lit: Option<(f64, f64)>,
}

impl Engine {
    /// What scene `k` of the song on the wing holds.
    #[must_use]
    pub fn wing_scene_summary(&self, index: usize) -> Option<SceneSummary> {
        let (artist, _) = self.wing_song()?;
        let scene = self.wing_scenes().get(index)?;
        Some(self.scene_summary(artist, scene))
    }

    /// What a scene of artist `a` holds.
    #[must_use]
    pub fn scene_summary(&self, artist: usize, scene: &Scene) -> SceneSummary {
        let artist_ref = self.show.lineup.artists.get(artist);
        let vals = self.scene_values(scene, artist_ref);
        let effects = self.scene_effects(scene, artist_ref);
        let is_lit = |values: &lc_model::PartialLook| values.dim.is_none_or(|dim| dim > 0.0);
        let mut lit: Vec<u32> = vals
            .iter()
            .filter(|(_, values)| is_lit(values))
            .map(|(id, _)| *id)
            .chain(effects.iter().flat_map(|effect| effect.ids.iter().copied()))
            .collect();
        lit.sort_unstable();
        lit.dedup();
        let mut colours: Vec<((i64, i64), usize)> = Vec::new();
        let mut sum = SceneSummary {
            fx: effects.len(),
            ..SceneSummary::default()
        };
        for values in vals.values().filter(|values| is_lit(values)) {
            sum.moves |= values.pan.is_some() || values.tilt.is_some();
            sum.zoom |= values.zoom.is_some();
            if values.hue.is_some() || values.sat.is_some() {
                // Round to 10 degrees and 10 % so near-equal colours count as one; a
                // saturation without a hue is white or a pale tint.
                let key = (
                    (values.hue.unwrap_or(0.0) / 10.0).round() as i64,
                    (values.sat.unwrap_or(100.0) / 10.0).round() as i64,
                );
                bump(&mut colours, key);
            }
        }
        colours.sort_by_key(|entry| std::cmp::Reverse(entry.1));
        sum.colours = colours
            .iter()
            .take(4)
            .map(|((hue_step, song_index), _)| (*hue_step as f64 * 10.0, *song_index as f64 * 10.0))
            .collect();
        sum.rig = self
            .show
            .fixtures
            .iter()
            .map(|fixture| {
                let [x, y, z] = self.show.position(fixture);
                let values = vals.get(&fixture.id);
                RigDot {
                    x,
                    y,
                    z,
                    // Lit without a colour of its own: open white.
                    lit: lit.binary_search(&fixture.id).is_ok().then(|| {
                        (
                            values.and_then(|values| values.hue).unwrap_or(0.0),
                            values.and_then(|values| values.sat).unwrap_or(
                                if values.is_some_and(|values| values.hue.is_some()) {
                                    100.0
                                } else {
                                    0.0
                                },
                            ),
                        )
                    }),
                }
            })
            .collect();
        sum
    }

    /// The rig as the audience sees it right now (D129): what goes out on DMX, so in Blind
    /// without the programmer.
    #[must_use]
    pub fn stage_rig(&self) -> Vec<RigDot> {
        let out = self.on_stage();
        self.show
            .fixtures
            .iter()
            .map(|fixture| {
                let [x, y, z] = self.show.position(fixture);
                let lit = out
                    .get(&fixture.id)
                    .filter(|look| look.dim > 0.5)
                    .map(|look| (look.hue, look.sat));
                RigDot { x, y, z, lit }
            })
            .collect()
    }
}

/// Counts one more of `key`.
fn bump<T: PartialEq>(counts: &mut Vec<(T, usize)>, key: T) {
    match counts.iter_mut().find(|(x, _)| *x == key) {
        Some((_, n)) => *n += 1,
        None => counts.push((key, 1)),
    }
}

impl Engine {
    /// The scene playing in a song now, as (artist, song, scene).
    #[must_use]
    pub fn playing(&self) -> Option<(usize, usize, usize)> {
        self.lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song))
            .and_then(|play| play.scene.map(|scene| (play.artist, play.song, scene)))
    }
}
