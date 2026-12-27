//! Dragging a bar on the chart: where it lands, and putting it there.

use lc_engine::Engine;
use lc_model::lineup::clock_text;
use lc_model::{Artist, Song, Trigger};

use super::{mss, trig_text};

/// Start times land on 5 minutes.
const START_STEP: f64 = 300.0;

/// What is dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Drag {
    /// An artist's start time.
    Artist(usize),
    /// A scene's time or bar in its song: artist, song, scene.
    Scene(usize, usize, usize),
}

/// Where the bar lands when it is let go now: a start time, a time in the song, or a bar.
pub(super) fn landing_text(engine: &Engine, drag: Drag, moved: f64) -> Option<String> {
    let artists = &engine.show.lineup.artists;
    match drag {
        Drag::Artist(artist) => Some(moved_start(artists.get(artist)?, moved)),
        Drag::Scene(artist, song, scene) => {
            let song = artists.get(artist)?.songs.get(song)?;
            let moment = moved_moment(song, scene, moved)?;
            Some(match song.scenes[scene].trig {
                Trigger::Time => mss(moment),
                _ => format!("bar {moment}"),
            })
        }
    }
}

/// A bar was dragged `moved` seconds: changes the show.
pub(super) fn drop_bar(engine: &mut Engine, drag: Drag, moved: f64) {
    if moved.abs() < 1.0 {
        return;
    }
    let dropped = match drag {
        Drag::Artist(artist) => drop_artist(engine, artist, moved),
        Drag::Scene(artist, song, scene) => drop_scene(engine, (artist, song, scene), moved),
    };
    if let Some(message) = dropped {
        engine.say(&message);
        engine.changed();
    }
}

fn drop_artist(engine: &mut Engine, artist: usize, moved: f64) -> Option<String> {
    let artist = engine.show.lineup.artists.get_mut(artist)?;
    artist.slot = moved_start(artist, moved);
    Some(format!("{} starts at {}", artist.name, artist.slot))
}

fn drop_scene(
    engine: &mut Engine,
    (artist, song, scene): (usize, usize, usize),
    moved: f64,
) -> Option<String> {
    let artist = engine.show.lineup.artists.get_mut(artist)?;
    let song = artist.songs.get_mut(song)?;
    let moment = moved_moment(song, scene, moved)?;
    let scene = &mut song.scenes[scene];
    scene.at = moment;
    Some(format!("{} {}", scene.name, trig_text(scene)))
}

fn moved_start(artist: &Artist, moved: f64) -> String {
    clock_text(((artist.start() + moved) / START_STEP).round() * START_STEP)
}

/// The scene's new second, or its new bar when it waits for one.
fn moved_moment(song: &Song, scene: usize, moved: f64) -> Option<f64> {
    let trigger = song.scenes.get(scene)?.trig;
    let start = Engine::cue_times(song)
        .get(scene)
        .map_or(0.0, |times| times.0);
    let second = (start + moved).clamp(0.0, song.len);
    Some(if trigger == Trigger::Time {
        second.round()
    } else {
        ((second * song.bpm / 240.0).round() + 1.0).max(1.0)
    })
}

#[cfg(test)]
#[path = "../../../tests/shared/lineup/drag.rs"]
mod tests;
