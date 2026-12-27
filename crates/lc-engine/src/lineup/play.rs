//! Playing the line-up: starting a song, Go, the next song with its mini .zong, and the
//! tick that fires scenes on time or on a bar.

use super::lineup::{Layer, LineupPlay, Phase};
use crate::tr;
use crate::trf;
use crate::{Engine, Values};
use lc_model::{PartialLook, Scene, Song, Trigger};

/// Beats in a bar.
const BAR: f64 = 4.0;

/// The bar a song is in after so many beats; the first one is 1.
fn bar_at(beats: f64) -> u32 {
    (beats / BAR) as u32 + 1
}

/// Whether a scene starts by itself at this point of its song.
fn is_due(scene: &Scene, sec: f64, bar: u32) -> bool {
    match scene.trig {
        Trigger::Go => false,
        Trigger::Time => sec >= scene.at,
        Trigger::Bar => f64::from(bar) >= scene.at,
    }
}

impl Engine {
    /// The line-up's values on top of the rest: fading from where it was to the scene. A
    /// scene is the full picture (D113): brightness it doesn't set fades to 0, so the stage
    /// looks as the scene was built, whatever played before.
    pub(crate) fn lineup_values(&self, time: f64) -> Values {
        let layer = &self.lineup.layer;
        let progress = if layer.fade > 0.0 {
            ((time - layer.started_at) / layer.fade).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let none = PartialLook::default();
        let mut out = Values::new();
        for id in layer.from.keys().chain(layer.to.keys()) {
            if out.contains_key(id) {
                continue;
            }
            let (from_look, to_look) = (
                layer.from.get(id).unwrap_or(&none),
                layer.to.get(id).unwrap_or(&none),
            );
            let mut mixed = PartialLook::default();
            for attr in lc_model::ATTRIBUTES.iter().map(|info| info.attr) {
                let (from_value, to_value) = (from_look.get(attr), to_look.get(attr));
                let dim = attr == lc_model::Attribute::Dim;
                let target = match to_value {
                    Some(x) => x,
                    None if dim && from_value.is_some() => 0.0,
                    None => match from_value {
                        Some(x) => x,
                        None => continue,
                    },
                };
                let from = from_value.unwrap_or(if dim { 0.0 } else { target });
                mixed.set(attr, (target - from).mul_add(progress, from));
            }
            out.insert(*id, mixed);
        }
        out
    }

    /// Fades to a scene, the full picture (D113): what it doesn't light goes dark, its
    /// effects replace the last ones.
    fn lineup_fire(&mut self, scene: &Scene, artist_index: usize, time: f64) {
        let artist = self.artist(artist_index).cloned();
        let from = self.lineup_values(time);
        let target = self.scene_values(scene, artist.as_ref());
        let effects = self.scene_effects(scene, artist.as_ref());
        self.lineup.layer = crate::lineup::lineup::Layer {
            from,
            to: target,
            started_at: time,
            fade: scene.fade,
            fx: effects,
        };
        self.specials_go(scene, artist_index);
    }

    /// Plays song `s` of artist `a` from its first scene.
    pub fn song_start(&mut self, artist_index: usize, song_index: usize) {
        let now = self.now;
        let Some(song) = self
            .artist(artist_index)
            .and_then(|z| z.songs.get(song_index))
        else {
            return self.warn(tr("That was the last song of the night"));
        };
        let message = format!(
            "{}: {}",
            self.show.lineup.artists[artist_index].name, song.name
        );
        self.lineup.play = Some(LineupPlay {
            artist: artist_index,
            song: song_index,
            scene: None,
            sec: 0.0,
            bar: 1,
            phase: Phase::Song,
            started_at: now,
            beats: 0.0,
            last: now,
            end: false,
        });
        self.lineup.cued_song = Some((artist_index, song_index));
        self.wing_check();
        self.scene_fire(0, now);
        self.say(&message);
    }

    pub(crate) fn scene_fire(&mut self, scene_index: usize, time: f64) {
        let Some(play) = &self.lineup.play else {
            return;
        };
        let (artist_index, song_index) = (play.artist, play.song);
        let Some(sc) = self.scene(artist_index, song_index, scene_index).cloned() else {
            return;
        };
        if let Some(play) = &mut self.lineup.play {
            play.scene = Some(scene_index);
        }
        self.wing.playing_level = 1.0;
        self.lineup_fire(&sc, artist_index, time);
    }

    /// The tempo a song plays at: a live song follows the tapped tempo (D157).
    pub(super) fn song_bpm(&self, song: &Song) -> f64 {
        if song.live && self.tempo.tap_bpm > 0.0 {
            self.tempo.tap_bpm
        } else {
            song.bpm
        }
    }

    /// Moves the playing song to a point further on: its clock, its bar, and `scene` or the
    /// last scene after it that started by itself before that point.
    pub(super) fn song_go_on(&mut self, scene: usize, sec: f64, beats: f64) {
        let now = self.now;
        let Some(play) = &mut self.lineup.play else {
            return;
        };
        play.started_at = now - sec;
        play.sec = sec;
        play.beats = beats;
        play.bar = bar_at(beats);
        let (artist, song, bar) = (play.artist, play.song, play.bar);
        let mut reached = scene;
        while self
            .scene(artist, song, reached + 1)
            .is_some_and(|next| is_due(next, sec, bar))
        {
            reached += 1;
        }
        // The song started with its first scene, so only a later one has to be fired.
        if reached > 0 {
            self.scene_fire(reached, now);
        }
    }

    /// Go in the line-up: the next scene of the song, or play song `s` of artist `a`.
    pub fn song_go(&mut self, artist_index: usize, song_index: usize) {
        let Some(play) = self
            .lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song))
        else {
            return self.song_start(artist_index, song_index);
        };
        let next = play.scene.map_or(0, |scene_index| scene_index + 1);
        if let Some(sc) = self.scene(play.artist, play.song, next) {
            let message = format!("Scene {}: {}", next + 1, sc.name);
            self.scene_fire(next, self.now);
            self.say(&message);
        } else {
            self.warn(tr("Last scene of this song: tap Next song"));
        }
    }

    /// Next song: its mini .zong plays first (if it has scenes), then the next song, or the
    /// next artist's first. With nothing playing, the song after `(a, s)`… or `(a, s)` itself.
    pub fn next_song(&mut self, artist_index: usize, song_index: usize) {
        let Some(play) = &self.lineup.play else {
            return self.song_start(artist_index, song_index);
        };
        let (playing_artist, playing_song) = (play.artist, play.song);
        let lineup = &self.show.lineup;
        let next = if lineup.artists[playing_artist]
            .songs
            .get(playing_song + 1)
            .is_some()
        {
            (playing_artist, playing_song + 1)
        } else {
            (playing_artist + 1, 0)
        };
        if lineup
            .artists
            .get(next.0)
            .is_none_or(|artist| artist.songs.is_empty())
        {
            return self.warn(tr("That was the last song of the night"));
        }
        match lineup
            .out_of(playing_artist, playing_song)
            .filter(|interlude_ref| !interlude_ref.is_empty())
            .cloned()
        {
            Some(interlude) => {
                let message = format!("Transition: {}", interlude.name);
                // The wing already holds the coming song's scenes (D119).
                self.lineup.cued_song = Some(next);
                if let Some(play) = &mut self.lineup.play {
                    play.phase = Phase::Interlude {
                        interlude,
                        step: 0,
                        step_started: self.now,
                        next,
                    };
                }
                self.interlude_step(0);
                self.say(&message);
            }
            None => self.song_start(next.0, next.1),
        }
    }

    fn interlude_step(&mut self, step: usize) {
        let now = self.now;
        let Some(LineupPlay {
            phase: Phase::Interlude {
                interlude, next, ..
            },
            ..
        }) = &self.lineup.play
        else {
            return;
        };
        let next = *next;
        let Some(sc) = interlude.scenes.get(step).cloned() else {
            return self.song_start(next.0, next.1);
        };
        if let Some(LineupPlay {
            phase:
                Phase::Interlude {
                    step: pk,
                    step_started: kt,
                    ..
                },
            ..
        }) = &mut self.lineup.play
        {
            *pk = step;
            *kt = now;
        }
        self.lineup_fire(&sc, next.0, now);
    }

    /// Stops the line-up; the lights stay as they are until another scene or Clear.
    pub fn lineup_stop(&mut self) {
        self.lineup.play = None;
        self.say(tr("The line-up stopped: the lights stay as they are"));
    }

    /// Lights off for the line-up's layer (the rest of the stage stays).
    pub fn lineup_release(&mut self) {
        self.lineup.play = None;
        self.lineup.layer = Layer::default();
        self.say(tr("The line-up let go of the stage"));
    }

    /// Every tick: scenes on time or on a bar; the mini .zong's holds; the next
    /// song by itself where the artist wants that.
    pub(crate) fn lineup_tick(&mut self, time: f64) {
        let bpm = self
            .lineup
            .play
            .as_ref()
            .and_then(|play| self.artist(play.artist)?.songs.get(play.song))
            .map_or(0.0, |song| self.song_bpm(song));
        let Some(play) = &mut self.lineup.play else {
            return;
        };
        let elapsed = (time - play.last).max(0.0);
        play.last = time;
        if let Phase::Interlude {
            interlude,
            step: step_index,
            step_started: kt,
            ..
        } = &play.phase
        {
            let (step, step_time) = (*step_index, *kt);
            if interlude
                .scenes
                .get(step)
                .is_none_or(|scene| time - step_time >= scene.fade + scene.hold)
            {
                self.interlude_step(step + 1);
            }
            return;
        }
        let (artist_index, song_index) = (play.artist, play.song);
        let Some(song) = self
            .show
            .lineup
            .artists
            .get(artist_index)
            .and_then(|artist| artist.songs.get(song_index))
        else {
            self.lineup.play = None;
            return;
        };
        play.beats += elapsed * bpm / 60.0;
        play.sec = time - play.started_at;
        let bar = bar_at(play.beats);
        play.bar = bar;
        let next = play.scene.map_or(0, |scene_index| scene_index + 1);
        let due = song
            .scenes
            .get(next)
            .is_some_and(|scene| is_due(scene, play.sec, bar));
        let over = play.sec >= song.len && !play.end;
        let name = song.name.clone();
        if over {
            play.end = true;
        }
        if due {
            self.scene_fire(next, time);
        }
        if over {
            if self.show.lineup.artists[artist_index].auto {
                self.next_song(artist_index, song_index);
            } else {
                self.say(&trf("\"{}\" is over: tap Next song", &[&name]));
            }
        }
    }
}
