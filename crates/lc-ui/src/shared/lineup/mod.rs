//! The line-up on Build screen 2 (D103, D104), as a Gantt chart: one row per building block,
//! the event (.zhow), its artists (.zinger), their songs (.zong), and each song's scenes
//! (.zcene) and mini .zong. Drag an artist to move their start time, drag a scene on time or
//! on a bar to move it in its song. Under the chart: what the picked block holds.

use lc_engine::tr;
use std::collections::HashSet;

use eframe::egui::{self, Color32, RichText, Ui};
use lc_engine::Engine;
use lc_model::Trigger;
use lc_model::lineup::clock_text;

use crate::App;
use lc_widgets::theme::{self};

mod bars;
use bars::drop_bar;
mod chart;
mod detail;
mod rows;

/// The level of a building block in the chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lv {
    #[default]
    Zhow,
    Artist,
    Song,
    Scene,
    Interlude,
}

/// What the line-up can do, from its buttons, the chart and the keys (D109).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Go,
    Next,
    Stop,
    Release,
    Zoom(bool),
    Store,
    Artist,
    Song(usize),
    Play(usize, usize),
}

/// The picked block: its level, artist, song and scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FSel {
    pub level: Lv,
    pub artist: usize,
    pub song: usize,
    pub scene: usize,
}

impl FSel {
    /// The name this block has, to rename it; the event and interludes have none here.
    pub(crate) const fn named(self) -> Option<lc_engine::Named> {
        match self.level {
            Lv::Artist => Some(lc_engine::Named::Artist(self.artist)),
            Lv::Song => Some(lc_engine::Named::Song(self.artist, self.song)),
            Lv::Scene => Some(lc_engine::Named::Scene(self.artist, self.song, self.scene)),
            Lv::Zhow | Lv::Interlude => None,
        }
    }
}

/// The line-up page's own state.
pub(crate) struct LineupUi {
    pub sel: FSel,
    /// Rows that are open ("f", "a0", "a0s1").
    pub open: HashSet<String>,
    /// Pixels per minute.
    pub zoom: f32,
    /// A bar being dragged and how far.
    drag: Option<(Drag, f32)>,
    /// The file list is open; with `upd`, a .zinger replaces the artist of its name.
    files: bool,
    upd: bool,
    /// The song last opened because it started playing (D123).
    shown: Option<(usize, usize)>,
    /// What to find in the line-up (D133), and which hit is shown.
    find: String,
    hit: usize,
}

impl Default for LineupUi {
    fn default() -> Self {
        Self {
            sel: FSel::default(),
            open: ["f", "a0", "a0s0"].map(String::from).into(),
            zoom: 24.0,
            drag: None,
            files: false,
            upd: false,
            shown: None,
            find: String::new(),
            hit: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
    Artist(usize),
    Scene(usize, usize, usize),
}

const NAME_W: f32 = 250.0;
const ROW_H: f32 = 28.0;

/// Which song of which artist a row or a panel is about.
#[derive(Clone, Copy)]
struct SongPlace {
    artist: usize,
    song: usize,
}

impl SongPlace {
    fn of(picked: FSel) -> Self {
        Self {
            artist: picked.artist,
            song: picked.song,
        }
    }

    /// The selection for this song itself, or for something in it.
    fn picked(self, level: Lv, scene: usize) -> FSel {
        FSel {
            level,
            artist: self.artist,
            song: self.song,
            scene,
        }
    }
}

/// One bar on a row.
struct Bar {
    t0: f64,
    t1: f64,
    fill: Color32,
    text: String,
    drag: Option<Drag>,
    now: bool,
}

/// One row of the chart.
struct Row {
    lvl: u8,
    key: Option<String>,
    label: String,
    warn: bool,
    sel: FSel,
    bars: Vec<Bar>,
    /// What a scene holds, drawn as icons after its name (D123).
    sum: Option<lc_engine::SceneSummary>,
}

impl Row {
    /// Something in this row plays now (D123): it is lit in amber.
    fn now(&self) -> bool {
        self.bars.iter().any(|bar| bar.now)
    }
}

/// Time into the night: "0 h", "0:15", "1 h", "1:30".
fn hours_in(seconds: f64) -> String {
    let minutes = (seconds.max(0.0) / 60.0).round() as u32;
    if minutes.is_multiple_of(60) {
        format!("{} h", minutes / 60)
    } else {
        format!("{}:{:02}", minutes / 60, minutes % 60)
    }
}

fn mss(seconds: f64) -> String {
    let seconds = seconds.max(0.0) as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn trig_text(scene: &lc_model::Scene) -> String {
    match scene.trig {
        Trigger::Go => tr("on Go").into(),
        Trigger::Time => format!("at {}", mss(scene.at)),
        Trigger::Bar => format!("at bar {}", scene.at),
    }
}

impl App {
    /// The line-up page; every change made on it can be undone (D131).
    pub(crate) fn lineup_page(&mut self, ui: &mut Ui, engine: &mut Engine) {
        let before = engine.show.lineup.clone();
        self.lineup_page_in(ui, engine);
        if engine.show.lineup != before {
            engine.undo_push_lineup(before);
        }
    }

    fn lineup_page_in(&mut self, ui: &mut Ui, engine: &mut Engine) {
        // Space (Go) and N (next song) are in keys.rs, for every page (D156).
        // The song picked here is the one on the faders while nothing else plays (D119).
        let sel = self.lineup.sel;
        if matches!(sel.level, Lv::Song | Lv::Scene)
            && engine.lineup.cued_song != Some((sel.artist, sel.song))
        {
            engine.cue_song(sel.artist, sel.song);
        }
        // A song that starts playing opens in the chart, so its scene in amber is in view.
        let playing = engine
            .lineup
            .play
            .as_ref()
            .map(|play| (play.artist, play.song));
        if playing.is_some() && playing != self.lineup.shown {
            if let Some((artist, song)) = playing {
                for key in [
                    "f".into(),
                    format!("a{artist}"),
                    format!("a{artist}s{song}"),
                ] {
                    self.lineup.open.insert(key);
                }
            }
            self.lineup.shown = playing;
        }
        self.lineup_bar(ui, engine);
        ui.add_space(4.0);
        let rows = self.lineup_rows(engine);
        egui::ScrollArea::vertical()
            .id_salt("gantt")
            .max_height((ui.available_height() * 0.5).max(180.0))
            .show(ui, |ui| self.gantt(ui, engine, &rows));
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt("gdet")
            .show(ui, |ui| self.lineup_detail(ui, engine));
    }

    /// Does one line-up action.
    pub(crate) fn act(&mut self, engine: &mut Engine, act: Act) {
        let sl = self.lineup.sel;
        // Studio prepares the show; playing the line-up is for the console (D181).
        if self.studio
            && matches!(
                act,
                Act::Go | Act::Next | Act::Stop | Act::Release | Act::Play(..)
            )
        {
            return;
        }
        match act {
            Act::Go => engine.song_go(sl.artist, sl.song),
            Act::Next => engine.next_song(sl.artist, sl.song),
            Act::Stop => engine.lineup_stop(),
            Act::Release => engine.lineup_release(),
            Act::Zoom(i) => {
                let z = self.lineup.zoom;
                self.lineup.zoom = if i {
                    (z * 1.5).min(90.0)
                } else {
                    (z / 1.5).max(2.0)
                };
            }
            Act::Store => {
                if matches!(sl.level, Lv::Zhow | Lv::Artist) {
                    engine.warn(tr(
                        "Pick a song in the chart first, then store the scene into it",
                    ));
                } else if let Some(scene) = engine.scene_store(sl.artist, sl.song) {
                    self.lineup.sel = FSel {
                        level: Lv::Scene,
                        scene,
                        ..sl
                    };
                    self.lineup
                        .open
                        .insert(format!("a{}s{}", sl.artist, sl.song));
                }
            }
            Act::Artist => {
                // After the last artist, on the next 5 minutes; the first at 0:00 (D119).
                let end = engine.plan().iter().map(|plan| plan.t1).fold(0.0, f64::max);
                let at = (end / 300.0).ceil() * 300.0;
                let artist = engine.show.lineup.add_artist(at);
                self.lineup.sel = FSel {
                    level: Lv::Artist,
                    artist,
                    song: 0,
                    scene: 0,
                };
                self.lineup.open.insert(format!("a{artist}"));
                engine.changed();
                engine.say(&format!(
                    "Artist {} added at {} with one song",
                    artist + 1,
                    clock_text(at)
                ));
            }
            Act::Song(artist) => {
                if let Some(song) = engine.show.lineup.add_song(artist) {
                    self.lineup.sel = FSel {
                        level: Lv::Song,
                        artist,
                        song,
                        scene: 0,
                    };
                    self.lineup.open.insert(format!("a{artist}"));
                    engine.changed();
                }
            }
            Act::Play(artist, song) => {
                self.lineup.sel = FSel {
                    level: Lv::Song,
                    artist,
                    song,
                    scene: 0,
                };
                engine.song_start(artist, song);
            }
        }
    }
}

fn head(text: &str) -> RichText {
    RichText::new(text).font(theme::head(16.0))
}

fn span(plan: &[lc_engine::Plan]) -> (f64, f64) {
    let t0 = plan
        .iter()
        .map(|entry| entry.t0)
        .fold(f64::INFINITY, f64::min);
    let t0 = if t0.is_finite() { t0 } else { 0.0 };
    let t1 = plan
        .iter()
        .map(|entry| entry.t1)
        .fold(t0 + 3600.0, f64::max);
    (t0, t1)
}
