//! The show clock on screen 2 (D213): time left in the song and in the artist's set, and
//! what comes next.

use crate::Engine;
use crate::lineup::lineup::Phase;

/// Where the night stands, for the clock.
#[derive(Clone, Debug, PartialEq)]
pub struct Countdown {
    /// Seconds left in the song that plays (None: nothing plays).
    pub song_left: Option<f64>,
    /// Seconds left in the artist's set: this song's rest and the songs after it.
    pub set_left: Option<f64>,
    /// The song after this one (artist, song), also into the next artist.
    pub next: Option<(usize, usize)>,
}

impl Engine {
    /// The clock's numbers now.
    #[must_use]
    pub fn countdown(&self) -> Countdown {
        let lineup = &self.show.lineup;
        let after = |(artist, song): (usize, usize)| {
            if lineup
                .artists
                .get(artist)
                .is_some_and(|z| song + 1 < z.songs.len())
            {
                return Some((artist, song + 1));
            }
            (artist + 1..lineup.artists.len())
                .find(|a| !lineup.artists[*a].songs.is_empty())
                .map(|a| (a, 0))
        };
        let play = self
            .lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song));
        let Some(play) = play else {
            // Nothing plays: next is the picked song (or the first one, or the one a mini
            // .zong leads into).
            let next = match self.lineup.play.as_ref().map(|play| &play.phase) {
                Some(Phase::Interlude { next, .. }) => Some(*next),
                _ => self.lineup.cued_song,
            };
            let next = next.or_else(|| {
                lineup
                    .artists
                    .iter()
                    .position(|z| !z.songs.is_empty())
                    .map(|a| (a, 0))
            });
            return Countdown {
                song_left: None,
                set_left: None,
                next,
            };
        };
        let songs = &lineup.artists[play.artist].songs;
        let song_left = songs
            .get(play.song)
            .map(|song| (song.len - play.sec).max(0.0));
        let rest: f64 = songs.iter().skip(play.song + 1).map(|song| song.len).sum();
        Countdown {
            song_left,
            set_left: song_left.map(|left| left + rest),
            next: after((play.artist, play.song)),
        }
    }
}

/// Seconds as m:ss (or h:mm:ss past an hour).
#[must_use]
pub fn minutes(secs: f64) -> String {
    let total = secs.max(0.0).ceil() as u64;
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
#[path = "../../tests/lineup/countdown.rs"]
mod tests;
