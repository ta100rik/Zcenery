//! The line-up (D103, D104): artists (.zinger), their songs (.zong) with scenes (.zcene), and
//! mini .zongs between songs, played on top of what is on stage. A scene stores its values per
//! group where it can, so it lands on any venue once the artist's groups are merged with the
//! venue's. A scene is the full picture: what it doesn't light is dark (D113).

use lc_model::{Effect, Interlude};

use crate::Values;

/// The line-up while it plays (D103): what plays, the scene being edited, its layer on stage, the cued song and the copied scene.
#[derive(Default)]
pub struct Lineup {
    /// The line-up while it plays (D103); live only.
    pub play: Option<LineupPlay>,
    /// The scene being edited from the line-up (D113).
    pub editing: Option<SceneEdit>,
    /// The line-up's layer on stage: what its scenes set, fading, and their effects.
    pub(crate) layer: Layer,
    /// The song picked in the line-up for the wing while nothing plays (D119).
    pub cued_song: Option<(usize, usize)>,
    /// A copied scene, to paste into any song (D121).
    pub copied_scene: Option<lc_model::Scene>,
    /// The scene (artist, song, scene) the screens show on the stage because it is picked in
    /// the line-up. Only on the screens: the real lights don't follow it.
    pub preview: Option<(usize, usize, usize)>,
}

/// Where the line-up is.
#[derive(Clone, Debug)]
pub enum Phase {
    /// Song `s` of artist `a` plays.
    Song,
    /// A mini .zong plays (scene `k`, since `kt`), then song `next`.
    Interlude {
        interlude: Interlude,
        step: usize,
        step_started: f64,
        next: (usize, usize),
    },
}

/// The line-up while it plays.
#[derive(Clone, Debug)]
pub struct LineupPlay {
    pub artist: usize,
    pub song: usize,
    /// The scene playing in the song.
    pub scene: Option<usize>,
    /// Seconds into the song and the bar it is in.
    pub sec: f64,
    pub bar: u32,
    pub phase: Phase,
    pub(super) started_at: f64,
    pub(super) beats: f64,
    pub(super) last: f64,
    pub(super) end: bool,
}

/// The line-up's layer: fades from where the lights were to the scene's values.
#[derive(Clone, Debug, Default)]
pub(crate) struct Layer {
    pub(super) from: Values,
    pub(super) to: Values,
    pub(crate) started_at: f64,
    pub(super) fade: f64,
    pub(crate) fx: Vec<Effect>,
}

/// The scene being edited from the line-up (D113): song `s` of artist `a`, scene `c`, or a
/// new scene at the end of the song when `c` is `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneEdit {
    pub artist: usize,
    pub song: usize,
    pub scene: Option<usize>,
}

/// Times for the chart, in seconds after midnight.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub t0: f64,
    pub t1: f64,
    /// Per song: start, end, and the length of the mini .zong after it.
    pub songs: Vec<(f64, f64, f64)>,
}

/// Where a mini .zong lives: in the event's library (its id) or in a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterludeAt {
    Lib(u32),
    Song(usize, usize),
}
