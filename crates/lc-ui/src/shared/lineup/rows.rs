//! The rows of the line-up chart, from the event down to the scenes of open songs.

use std::collections::HashSet;

use lc_engine::{Engine, LineupPlay, Phase, Plan, tr};
use lc_model::{Artist, Interlude, Song, Trigger};
use lc_widgets::icons;
use lc_widgets::theme::{self, BRAND, FX, GRP};

use super::*;
use crate::App;

impl App {
    /// The chart's rows, from the event down to the scenes of open songs.
    pub(super) fn lineup_rows(&self, engine: &Engine) -> Vec<Row> {
        let plan = engine.plan();
        let mut rows = Rows {
            engine,
            open: &self.lineup.open,
            playing: engine.lineup.play.as_ref(),
            night_start: span(&plan).0,
            rows: Vec::new(),
        };
        rows.add_event(span(&plan));
        if rows.is_open("f") {
            for (artist_index, artist_plan) in plan.iter().enumerate() {
                rows.add_artist(artist_index, artist_plan);
            }
        }
        rows.rows
    }
}

/// A song's place in the night, in seconds after midnight.
#[derive(Clone, Copy)]
struct SongTimes {
    start: f64,
    end: f64,
    /// How long the interlude after it takes; 0 when there is none.
    interlude_length: f64,
}

impl SongTimes {
    fn of(planned: (f64, f64, f64)) -> Self {
        Self {
            start: planned.0,
            end: planned.1,
            interlude_length: planned.2,
        }
    }

    fn has_interlude(self) -> bool {
        self.interlude_length > 0.0
    }

    fn interlude_end(self) -> f64 {
        self.end + self.interlude_length
    }
}

/// Collects the rows top to bottom; a closed row hides what is under it.
struct Rows<'a> {
    engine: &'a Engine,
    open: &'a HashSet<String>,
    playing: Option<&'a LineupPlay>,
    night_start: f64,
    rows: Vec<Row>,
}

impl Rows<'_> {
    fn is_open(&self, key: &str) -> bool {
        self.open.contains(key)
    }

    fn add_event(&mut self, (start, end): (f64, f64)) {
        let lineup = &self.engine.show.lineup;
        let name = if lineup.name.is_empty() {
            &self.engine.show.name
        } else {
            &lineup.name
        };
        self.rows.push(Row {
            lvl: 0,
            key: Some("f".into()),
            label: name.clone(),
            warn: false,
            sum: None,
            sel: FSel::default(),
            bars: vec![Bar::plain(start, end, theme::KEYHI)],
        });
    }

    fn add_artist(&mut self, artist_index: usize, plan: &Plan) {
        let artist = &self.engine.show.lineup.artists[artist_index];
        let key = format!("a{artist_index}");
        self.rows.push(Row {
            lvl: 1,
            key: Some(key.clone()),
            label: artist.name.clone(),
            warn: has_unplaced_fixtures(artist),
            sum: None,
            sel: FSel {
                level: Lv::Artist,
                artist: artist_index,
                song: 0,
                scene: 0,
            },
            bars: self.artist_bars(artist_index, plan),
        });
        if !self.is_open(&key) {
            return;
        }
        for (song_index, song) in artist.songs.iter().enumerate() {
            let place = SongPlace {
                artist: artist_index,
                song: song_index,
            };
            self.add_song(place, song, SongTimes::of(plan.songs[song_index]));
        }
    }

    /// The whole set, with a dim bar for every interlude in it.
    fn artist_bars(&self, artist_index: usize, plan: &Plan) -> Vec<Bar> {
        let mut bars = vec![Bar {
            t0: plan.t0,
            t1: plan.t1,
            fill: BRAND.gamma_multiply(0.85),
            // Hours into the night, like the axis (D119).
            text: hours_in(plan.t0 - self.night_start),
            more: format!(" · {}", mss(plan.t1 - plan.t0)),
            drag: Some(Drag::Artist(artist_index)),
            now: self.playing.is_some_and(|play| play.artist == artist_index),
        }];
        let interludes = plan
            .songs
            .iter()
            .map(|planned| SongTimes::of(*planned))
            .filter(|times| times.has_interlude())
            .map(|times| Bar::plain(times.end, times.interlude_end(), theme::DIM));
        bars.extend(interludes);
        bars
    }

    fn add_song(&mut self, place: SongPlace, song: &Song, times: SongTimes) {
        let key = format!("a{}s{}", place.artist, place.song);
        let live = if song.live { tr(" · live") } else { "" };
        self.rows.push(Row {
            lvl: 2,
            key: Some(key.clone()),
            label: format!("{} {}", place.song + 1, song.name),
            warn: false,
            sum: None,
            sel: place.picked(Lv::Song, 0),
            bars: vec![Bar {
                t0: times.start,
                t1: times.end,
                fill: GRP.gamma_multiply(0.85),
                text: format!("{} BPM{live}", song.bpm),
                more: format!(" · {}", mss(times.end - times.start)),
                drag: None,
                now: self
                    .playing_in(place)
                    .is_some_and(|play| matches!(play.phase, Phase::Song)),
            }],
        });
        if !self.is_open(&key) {
            return;
        }
        self.add_scenes(place, song, times.start);
        let interlude = self.engine.show.lineup.out_of(place.artist, place.song);
        if let Some(interlude) = interlude.filter(|_| times.has_interlude()) {
            self.add_interlude(place, interlude, times);
        }
    }

    fn add_scenes(&mut self, place: SongPlace, song: &Song, song_start: f64) {
        let playing_scene = self.playing_in(place).and_then(|play| play.scene);
        for (scene_index, (start, end)) in Engine::cue_times(song).into_iter().enumerate() {
            let scene = &song.scenes[scene_index];
            let summary = self.engine.scene_summary(place.artist, scene);
            let movable = matches!(scene.trig, Trigger::Time | Trigger::Bar);
            self.rows.push(Row {
                lvl: 3,
                key: None,
                label: scene.name.clone(),
                // Icons say what is in it, so no file word (D123).
                warn: false,
                sel: place.picked(Lv::Scene, scene_index),
                bars: vec![Bar {
                    t0: song_start + start,
                    t1: song_start + end,
                    fill: scene_colour(&summary),
                    text: match scene.trig {
                        Trigger::Bar => format!("bar {}", scene.at),
                        Trigger::Time => mss(scene.at),
                        trigger => trigger.name().into(),
                    },
                    more: String::new(),
                    drag: movable.then_some(Drag::Scene(place.artist, place.song, scene_index)),
                    now: playing_scene == Some(scene_index),
                }],
                sum: Some(summary),
            });
        }
    }

    fn add_interlude(&mut self, place: SongPlace, interlude: &Interlude, times: SongTimes) {
        let mut bar = Bar::plain(times.end, times.interlude_end(), FX);
        bar.now = self
            .playing_in(place)
            .is_some_and(|play| matches!(play.phase, Phase::Interlude { .. }));
        self.rows.push(Row {
            lvl: 3,
            key: None,
            label: format!("↪ {}", interlude.name),
            warn: false,
            sum: None,
            sel: place.picked(Lv::Interlude, 0),
            bars: vec![bar],
        });
    }

    /// What plays now, when it is this song or the interlude after it.
    fn playing_in(&self, place: SongPlace) -> Option<&LineupPlay> {
        self.playing
            .filter(|play| play.artist == place.artist && play.song == place.song)
    }
}

/// A scene's bar has the colour the scene uses most; grey when it sets none.
fn scene_colour(summary: &lc_engine::SceneSummary) -> Color32 {
    summary
        .colours
        .first()
        .map_or(theme::DIM, |&(hue, saturation)| {
            icons::beam(hue, saturation)
        })
}

/// The artist brings fixtures that are not on the stage yet.
fn has_unplaced_fixtures(artist: &Artist) -> bool {
    artist.fixtures.iter().any(|own| own.id.is_none())
}

impl Bar {
    /// A bar without text that cannot be dragged.
    fn plain(t0: f64, t1: f64, fill: Color32) -> Self {
        Self {
            t0,
            t1,
            fill,
            text: String::new(),
            more: String::new(),
            drag: None,
            now: false,
        }
    }
}
