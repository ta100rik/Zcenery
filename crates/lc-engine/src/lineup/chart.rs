//! Times for the line-up's chart: when each artist and song is on, and where each scene
//! sits in its song.

use super::lineup::Plan;
use crate::Engine;
use lc_model::{Interlude, Song, Trigger};

impl Engine {
    /// When each artist and song is on, for the chart: artists start at their time, songs
    /// follow each other with their mini .zong in between.
    #[must_use]
    pub fn plan(&self) -> Vec<Plan> {
        let lineup = &self.show.lineup;
        lineup
            .artists
            .iter()
            .enumerate()
            .map(|(artist_index, z)| {
                let mut time = z.start();
                let start = time;
                let count = z.songs.len();
                let songs: Vec<(f64, f64, f64)> = z
                    .songs
                    .iter()
                    .enumerate()
                    .map(|(song_index, song)| {
                        let song_start = time;
                        time += song.len;
                        let song_end = if song_index + 1 < count {
                            lineup
                                .out_of(artist_index, song_index)
                                .map_or(0.0, Interlude::len)
                        } else {
                            0.0
                        };
                        let entry = (song_start, time, song_end);
                        time += song_end;
                        entry
                    })
                    .collect();
                let first_start = songs.first().map_or(start, |x: &(f64, f64, f64)| x.0);
                Plan {
                    t0: first_start,
                    t1: time,
                    songs,
                }
            })
            .collect()
    }

    /// Where each scene sits in its song (start, end in seconds into the song).
    #[must_use]
    pub fn cue_times(song: &Song) -> Vec<(f64, f64)> {
        let count = song.scenes.len();
        let mut prev = 0.0f64;
        let starts: Vec<f64> = song
            .scenes
            .iter()
            .enumerate()
            .map(|(step_index, scene_index)| {
                let offset = match scene_index.trig {
                    Trigger::Time => scene_index.at,
                    Trigger::Bar => (scene_index.at - 1.0) * 240.0 / song.bpm,
                    _ if step_index == 0 => 0.0,
                    _ => prev + ((song.len - prev) / (count - step_index + 1) as f64).max(5.0),
                };
                prev = offset.clamp(0.0, song.len);
                prev
            })
            .collect();
        (0..count)
            .map(|index| {
                (
                    starts[index],
                    starts.get(index + 1).copied().unwrap_or(song.len),
                )
            })
            .collect()
    }
}
