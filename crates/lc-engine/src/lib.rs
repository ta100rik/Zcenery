//! The light engine: programmer, the line-up's scenes, effects and merging into DMX (D25).
//!
//! The engine owns the live state. Time is passed in (seconds), so everything here can be
//! tested without a clock, a screen or hardware.

mod lineup;
mod playback;
mod save;
mod stage;
mod studio;
mod text;
mod wing;

use std::collections::BTreeMap;

use lc_model::{PartialLook, Show};

pub use lineup::countdown::{Countdown, minutes};
pub use lineup::fog::{Cut, FogRun};
pub use lineup::lineup::{InterludeAt, Lineup, LineupPlay, Phase, Plan, SceneEdit};
pub use lineup::resume;
pub use playback::beat::Tempo;
pub use playback::effects::FxNow;
pub use playback::keys::Key;
pub use playback::own_beat::{BeatNow, BeatOf, OwnTaps};
pub use playback::playback::Output;
pub use playback::programmer::{Block, COLOURS, INTENSITIES, POSITIONS, PartView, Programmer};
pub use playback::specials::{Specials, special_label, special_name};
pub use playback::steps::{look_at, path_of};
pub use stage::building::{StageWarning, ready_stage_name};
pub use stage::check::Check;
pub use stage::plan::{
    CircuitLoad, DEVICES_PER_LINE, POWER_FACTOR, PowerPlan, SAFE, Supply, UniverseUse, circuit_of,
    default_circuit, power_plan, type_watts,
};
pub use stage::rdm;
pub use stage::scenery::Place;
pub use studio::diff;
pub use studio::suggest::Energy;
pub use text::lang::{LANGS, fixtures, lang, set_lang, tr, trf, tx};
pub use text::names::Named;
pub use wing::{RigDot, SceneSummary, Wing};

/// Values per fixture number.
pub type Values = BTreeMap<u32, PartialLook>;

/// Scene faders on one page of the wing (D119).
pub const STRIPS: usize = 11;
const UNDO_STEPS: usize = 30;

/// What Store or Delete waits for: a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Store,
    Delete,
}

/// Live state of one scene fader: its level, Flash held, and when it came up.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub level: f64,
    pub flash: bool,
    /// When it was last activated; the latest wins for LTP attributes.
    pub act: f64,
}

impl Run {
    /// Effective level: flash counts as full.
    #[must_use]
    pub const fn effective_level(&self) -> f64 {
        if self.flash { 1.0 } else { self.level }
    }
}

#[derive(Clone)]
struct UndoStep {
    prog: Values,
    parts: Vec<lc_model::ScenePart>,
    /// The fixtures, only for a change to them (a swap, D93); other steps leave them be.
    fixtures: Option<Vec<lc_model::Fixture>>,
    /// The line-up, only for a change to it (D131), and when that change was made.
    lineup: Option<(lc_model::Lineup, f64)>,
    /// The whole show before a change to the stage (D166): pieces, fixtures, room, and the
    /// scenes and groups a deleted fixture leaves; and when that change was made.
    stage: Option<(Box<lc_model::Show>, f64)>,
    /// When the step was made (`Engine::now`), for the undo history (D194).
    at: f64,
}

/// One step Undo can go back to (D194): what it was and when.
#[derive(Clone, Debug, PartialEq)]
pub struct UndoEntry {
    pub what: String,
    /// `Engine::now` when it was made.
    pub at: f64,
}

/// Artists, songs and scenes in a line-up.
fn lineup_counts(lineup: &lc_model::Lineup) -> (usize, usize, usize) {
    let songs = lineup.artists.iter().map(|artist| artist.songs.len()).sum();
    let scenes = lineup
        .artists
        .iter()
        .flat_map(|artist| &artist.songs)
        .map(|song| song.scenes.len())
        .sum();
    (lineup.artists.len(), songs, scenes)
}

/// "added", "removed" or None when `after` is `before`.
fn added_or_removed(before: usize, after: usize) -> Option<&'static str> {
    match after.cmp(&before) {
        std::cmp::Ordering::Greater => Some(tr("added")),
        std::cmp::Ordering::Less => Some(tr("removed")),
        std::cmp::Ordering::Equal => None,
    }
}

/// What changed from `before` to `after` in the line-up.
fn lineup_change(before: &lc_model::Lineup, after: &lc_model::Lineup) -> String {
    let (b, a) = (lineup_counts(before), lineup_counts(after));
    if let Some(how) = added_or_removed(b.0, a.0) {
        return trf("Line-up: artist {}", &[&how]);
    }
    if let Some(how) = added_or_removed(b.1, a.1) {
        return trf("Line-up: song {}", &[&how]);
    }
    if let Some(how) = added_or_removed(b.2, a.2) {
        return trf("Line-up: scene {}", &[&how]);
    }
    tr("Line-up edited").into()
}

/// What changed from `before` to `after` on the stage.
fn stage_change(before: &lc_model::Show, after: &lc_model::Show) -> String {
    if let Some(how) = added_or_removed(before.fixtures.len(), after.fixtures.len()) {
        let n = before.fixtures.len().abs_diff(after.fixtures.len());
        if n == 1 {
            return trf("Stage: fixture {}", &[&how]);
        }
        return trf("Stage: {} fixtures {}", &[&n, &how]);
    }
    if let Some(how) = added_or_removed(before.scenery.len(), after.scenery.len()) {
        return trf("Stage: scenery piece {}", &[&how]);
    }
    if before.lineup != after.lineup {
        return lineup_change(&before.lineup, &after.lineup);
    }
    tr("Stage: moved or changed").into()
}

pub struct Engine {
    pub show: Show,
    pub message: String,
    pub message_is_error: bool,
    undo: Vec<UndoStep>,
    pub now: f64,
    /// Goes up on every change to the show, for auto-save.
    pub edit_count: u64,
    /// Goes up on every Store or Update into a scene (D175: each one is a commit), with
    /// what was stored, like "Scene 3 in Intro".
    pub stores: u64,
    pub last_store: String,
    /// The rig check while it runs (D94): one fixture lit at a time.
    pub check: Option<Check>,
    /// The fixtures the last rig check found not working. Live only.
    pub failed_fixtures: Vec<u32>,
    /// What goes to the stage.
    pub output: Output,
    /// The programmer (red).
    pub programmer: Programmer,
    /// The tempo.
    pub tempo: Tempo,
    /// The taps on one effect or special alone.
    pub(crate) own_taps: OwnTaps,
    /// The line-up.
    pub lineup: Lineup,
    /// The specials.
    pub specials: Specials,
    /// The wing.
    pub wing: Wing,
    /// Fog and haze timers and their safety cut-off (D227).
    pub smoke: FogRun,
}

impl Engine {
    /// A show as it opens: nothing plays, grand master up.
    #[must_use]
    pub fn new(mut show: Show) -> Self {
        // Every line-up starts as the venue with one artist and one song (D109).
        let venue = show.name.clone();
        show.lineup.ensure_start(&venue);
        let walk = !show.walk.is_empty();
        let mut engine = Self {
            show,
            programmer: Programmer::default(),
            output: Output {
                grand_master: 1.0,
                walk,
                ..Output::default()
            },
            tempo: Tempo::default(),
            own_taps: OwnTaps::default(),
            specials: Specials::default(),
            lineup: Lineup::default(),
            wing: Wing {
                playing_level: 1.0,
                ..Wing::default()
            },
            message: String::new(),
            message_is_error: false,
            undo: vec![],
            now: 0.0,
            edit_count: 0,
            stores: 0,
            last_store: String::new(),
            check: None,
            failed_fixtures: vec![],
            smoke: FogRun::default(),
        };
        if let Some(saved) = engine.show.playback.take() {
            engine.restore(&saved);
        }
        engine.tick(0.0);
        engine
    }

    /// The example show: Koningsdag-2027, nothing playing yet.
    #[must_use]
    pub fn example() -> Self {
        Self::new(Show::example())
    }

    /// Replaces the show. Nothing plays until a song is picked, so nothing jumps on stage;
    /// the grand master comes back as saved, or stays where it is.
    pub fn load(&mut self, show: Show) {
        let grand_master = self.output.grand_master;
        let saved = show.playback.is_some();
        *self = Self::new(show);
        if !saved {
            self.output.grand_master = grand_master;
        }
        let name = &self.show.name;
        self.say(&trf(
            "Opened {}. Pick a song in the line-up to play it",
            &[&name],
        ));
        // Made with a newer Zcenery: the parts this one doesn't know stay in the show (and in
        // the file when it is saved), but they don't play here (D239).
        if let Some(made_with) = self.show.newer.clone() {
            self.warn(&trf(
                "Made with Zcenery {}, this is {}. Update to use everything; nothing is lost when you save",
                &[&made_with, &lc_model::APP_VERSION],
            ));
        }
    }

    pub fn say(&mut self, text: &str) {
        text.clone_into(&mut self.message);
        self.message_is_error = false;
    }

    pub fn warn(&mut self, text: &str) {
        text.clone_into(&mut self.message);
        self.message_is_error = true;
    }

    /// Marks the show as changed, for auto-save.
    pub fn changed(&mut self) {
        self.edit_count += 1;
    }

    /// Fixture numbers in order.
    #[must_use]
    pub fn order(&self) -> Vec<u32> {
        let mut ids: Vec<u32> = self
            .show
            .fixtures
            .iter()
            .map(|fixture| fixture.id)
            .collect();
        ids.sort_unstable();
        ids
    }

    fn undo_push(&mut self) {
        self.undo.push(UndoStep {
            prog: self.programmer.values.clone(),
            parts: self.programmer.parts.clone(),
            fixtures: None,
            lineup: None,
            stage: None,
            at: self.now,
        });
        if self.undo.len() > UNDO_STEPS {
            self.undo.remove(0);
        }
    }

    /// Like `undo_push`, and the fixtures too.
    pub(crate) fn undo_push_fixtures(&mut self) {
        self.undo_push();
        if let Some(step) = self.undo.last_mut() {
            step.fixtures = Some(self.show.fixtures.clone());
        }
    }

    /// Keeps the line-up as it was before a change (D131), for Undo. Changes within a second of
    /// the last one (typing a name, dragging) are one step.
    pub fn undo_push_lineup(&mut self, before: lc_model::Lineup) {
        let now = self.now;
        if let Some((_, last_at)) = self.undo.last_mut().and_then(|step| step.lineup.as_mut())
            && now - *last_at < 1.0
        {
            *last_at = now;
            return;
        }
        self.undo_push();
        if let Some(step) = self.undo.last_mut() {
            step.lineup = Some((before, now));
        }
    }

    /// Keeps the show as it was before a change to the stage (D166), for Undo. Changes within
    /// a second of the last one (a drag, a few taps on +) are one step.
    pub(crate) fn undo_push_stage(&mut self) {
        let now = self.now;
        if let Some((_, last_at)) = self.undo.last_mut().and_then(|step| step.stage.as_mut())
            && now - *last_at < 1.0
        {
            *last_at = now;
            return;
        }
        self.undo_push();
        let before = Box::new(self.show.clone());
        if let Some(step) = self.undo.last_mut() {
            step.stage = Some((before, now));
        }
    }

    /// The steps Undo can go back to, newest first, each with what it changed (D194).
    #[must_use]
    pub fn undo_steps(&self) -> Vec<UndoEntry> {
        let steps = &self.undo;
        (0..steps.len())
            .rev()
            .map(|i| {
                let step = &steps[i];
                let later = &steps[i + 1..];
                let what = if let Some((before, _)) = &step.stage {
                    let after = later
                        .iter()
                        .find_map(|next| next.stage.as_ref().map(|(show, _)| show.as_ref()))
                        .unwrap_or(&self.show);
                    stage_change(before, after)
                } else if let Some((before, _)) = &step.lineup {
                    let after = later
                        .iter()
                        .find_map(|next| {
                            next.lineup
                                .as_ref()
                                .map(|(lineup, _)| lineup)
                                .or_else(|| next.stage.as_ref().map(|(show, _)| &show.lineup))
                        })
                        .unwrap_or(&self.show.lineup);
                    lineup_change(before, after)
                } else if step.fixtures.is_some() {
                    tr("Fixtures swapped").into()
                } else {
                    tr("Light settings changed").into()
                };
                UndoEntry { what, at: step.at }
            })
            .collect()
    }

    /// Goes back to before step `n` of [`Engine::undo_steps`] (0 is the newest): takes back
    /// that step and every newer one.
    pub fn undo_to(&mut self, n: usize) {
        let count = (n + 1).min(self.undo.len());
        for _ in 1..count {
            self.undo_quiet();
        }
        self.undo();
    }

    fn undo_quiet(&mut self) {
        let Some(step) = self.undo.pop() else { return };
        self.take_back(step);
    }

    /// Takes back the last change to the programmer, the fixtures, the stage or the line-up.
    pub fn undo(&mut self) {
        let Some(step) = self.undo.pop() else {
            return self.warn(tr("Nothing to undo"));
        };
        self.take_back(step);
        let depth = self.undo.len();
        self.say(&trf("Undone ({} more steps)", &[&depth]));
    }

    fn take_back(&mut self, step: UndoStep) {
        self.programmer.values = step.prog;
        self.programmer.parts = step.parts;
        if let Some(fixtures) = step.fixtures {
            self.show.fixtures = fixtures;
            self.changed();
        }
        if let Some((lineup, _)) = step.lineup {
            self.show.lineup = lineup;
            self.changed();
        }
        if let Some((show, _)) = step.stage {
            self.show = *show;
            self.programmer
                .selection
                .retain(|id| self.show.fixture(*id).is_some());
            self.changed();
        }
    }
}

#[cfg(test)]
#[path = "../tests/lib/mod.rs"]
mod tests;

/// Koningsdag-2027 as it was with the generic fixtures (spot, wash, par, beam), before the
/// example got real ones (24 Dec 2026): the engine tests count on its known channels.
#[cfg(test)]
pub(crate) fn generic_example() -> lc_model::Show {
    lc_model::Show::open(include_str!("../tests/data/koningsdag-generic.zhow"))
        .expect("the test show opens")
}
