//! Resume after a power cut or crash (D200): where the show stood a moment ago (the song and
//! scene that played, the wing's page and scene faders, the grand master and programmer),
//! kept in a small file the console writes, so it comes back where it was. The song goes on as
//! if it had played meanwhile, because the band or DJ did.

use std::time::Duration;

use lc_model::SavedState;
use serde::{Deserialize, Serialize};

use crate::lineup::lineup::Phase;
use crate::{Engine, Run, tr, trf};

/// More than this off the song's own clock, the song was started again.
const JUMP: f64 = 0.5;

/// How far a song was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SongPosition {
    /// Seconds into the song.
    pub sec: f64,
    /// Beats into the song, which follow the tapped tempo.
    pub beats: f64,
}

/// Where the show stood.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Resume {
    /// The show it belongs to.
    pub show: String,
    /// The song that played (artist, song), and its scene.
    #[serde(default)]
    pub playing: Option<(usize, usize)>,
    #[serde(default)]
    pub scene: Option<usize>,
    /// How far that song was (none in a file from before 27 Dec 2026: it starts again).
    #[serde(default)]
    pub position: Option<SongPosition>,
    /// The tapped tempo, 0 when nothing was tapped.
    #[serde(default)]
    pub tap_bpm: f64,
    /// The song picked for the wing while nothing played.
    #[serde(default)]
    pub cued: Option<(usize, usize)>,
    /// The wing's page and each scene fader's level.
    #[serde(default)]
    pub page: usize,
    #[serde(default)]
    pub faders: Vec<f64>,
    /// The level of the scene that played (its own fader).
    #[serde(default = "full")]
    pub playing_level: f64,
    /// Grand master, programmer, selection, Haze and clock.
    #[serde(default)]
    pub playback: SavedState,
}

const fn full() -> f64 {
    1.0
}

impl Resume {
    /// Whether this is just `earlier` with `passed` more time on the song's clock: nobody
    /// changed anything and no scene started.
    #[must_use]
    pub fn follows(&self, earlier: &Self, passed: Duration) -> bool {
        let is_on_time = match (earlier.position, self.position) {
            (Some(before), Some(now)) => (now.sec - before.sec - passed.as_secs_f64()).abs() < JUMP,
            (before, now) => before == now,
        };
        let same_moment = Self {
            position: self.position,
            ..earlier.clone()
        };
        is_on_time && *self == same_moment
    }
}

impl Engine {
    /// Where the show stands now, to come back to after a power cut.
    #[must_use]
    pub fn resume_point(&self) -> Resume {
        let play = self
            .lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song));
        Resume {
            show: self.show.name.clone(),
            playing: play.map(|play| (play.artist, play.song)),
            scene: play.and_then(|play| play.scene),
            position: play.map(|play| SongPosition {
                sec: play.sec,
                beats: play.beats,
            }),
            tap_bpm: self.tempo.tap_bpm,
            cued: self.lineup.cued_song,
            page: self.wing.page,
            faders: self.wing.scene_faders.iter().map(|run| run.level).collect(),
            playing_level: self.wing.playing_level,
            playback: self.playback(),
        }
    }

    /// Back where the show stood `away` ago: the song goes on where it is by now, and the
    /// faders go back.
    /// Returns what it said, or None when there was nothing to bring back.
    pub fn resume(&mut self, point: &Resume, away: Duration) -> Option<String> {
        if point.show != self.show.name {
            return None;
        }
        self.restore(&point.playback);
        self.tempo.tap_bpm = point.tap_bpm;
        let exists = |song: (usize, usize)| {
            self.show
                .lineup
                .artists
                .get(song.0)
                .is_some_and(|artist| song.1 < artist.songs.len())
        };
        let mut said = tr("Back where the show was").to_owned();
        if let Some(song) = point.playing.filter(|song| exists(*song)) {
            self.song_start(song.0, song.1);
            let bpm = self.song_bpm(&self.show.lineup.artists[song.0].songs[song.1]);
            let away = away.as_secs_f64();
            let by_now = point
                .position
                .map_or_else(SongPosition::default, |then| SongPosition {
                    sec: then.sec + away,
                    beats: then.beats + away * bpm / 60.0,
                });
            self.song_go_on(point.scene.unwrap_or(0), by_now.sec, by_now.beats);
            let name = &self.show.lineup.artists[song.0].songs[song.1].name;
            let scene = self.playing().map_or(0, |(_, _, scene)| scene);
            said = trf(
                "Back where the show was: {}, scene {}",
                &[name, &(scene + 1)],
            );
        } else if let Some(song) = point.cued.filter(|song| exists(*song)) {
            self.cue_song(song.0, song.1);
        }
        let now = self.now;
        self.wing.scene_faders = point
            .faders
            .iter()
            .map(|level| Run {
                level: level.clamp(0.0, 1.0),
                flash: false,
                act: now,
            })
            .collect();
        self.wing.playing_level = point.playing_level.clamp(0.0, 1.0);
        self.wing.page = point.page.min(self.wing_pages() - 1);
        self.say(&said);
        Some(said)
    }
}

#[cfg(test)]
#[path = "../../tests/lineup/resume.rs"]
mod tests;
