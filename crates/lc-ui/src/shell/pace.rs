//! The pace of the pictures on screen: 30 a second while something moves. Studio rests while
//! nothing does, so an open Studio leaves the processor, the fan and the battery alone. Live
//! never rests: its screens always show the stage as it is now.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use eframe::egui;
use lc_engine::Engine;
use lc_model::FixtureLook;

/// Between two pictures while something moves.
const PACE: Duration = Duration::from_millis(33);
/// Between two pictures at rest: how soon news from outside (a download, a USB stick) shows.
/// A key, the mouse or a finger wakes the screen at once.
const REST_PACE: Duration = Duration::from_millis(250);
/// The full pace is kept this long after the last movement: a screen settles in a few pictures.
const SETTLE: Duration = Duration::from_secs(1);

/// Decides when the next picture is due.
pub(crate) struct Pace {
    due: Instant,
    moved_at: Instant,
    seen: Seen,
}

impl Pace {
    pub(crate) fn starting(now: Instant) -> Self {
        Self {
            due: now,
            moved_at: now,
            seen: Seen::default(),
        }
    }

    /// True when the stage or the show changed since the last picture, or a song plays.
    pub(crate) fn sees_movement(&mut self, engine: &Engine) -> bool {
        self.seen.differs_from(engine) || engine.lineup.play.is_some()
    }

    /// How long to wait for the next picture. `may_rest` is false for a screen that never rests.
    pub(crate) fn wait(&mut self, now: Instant, is_moving: bool, may_rest: bool) -> Duration {
        if is_moving || !may_rest {
            self.moved_at = now;
        }
        let pace = if now.duration_since(self.moved_at) < SETTLE {
            PACE
        } else {
            REST_PACE
        };
        let wait;
        (self.due, wait) = next_picture(self.due, now, pace);
        wait
    }
}

/// True when the operator touched a key, the mouse or the screen for this picture.
pub(crate) fn has_input(ctx: &egui::Context) -> bool {
    ctx.input(|input| {
        !input.events.is_empty() || input.pointer.any_down() || input.pointer.is_moving()
    })
}

/// What the last picture showed of the engine.
#[derive(Default)]
struct Seen {
    looks: BTreeMap<u32, FixtureLook>,
    message: String,
    edit_count: u64,
}

impl Seen {
    /// Compares with the engine as it is now, and remembers that.
    fn differs_from(&mut self, engine: &Engine) -> bool {
        let differs = self.looks != engine.output.fixtures
            || self.message != engine.message
            || self.edit_count != engine.edit_count;
        if differs {
            self.looks.clone_from(&engine.output.fixtures);
            self.message.clone_from(&engine.message);
            self.edit_count = engine.edit_count;
        }
        differs
    }
}

/// When the next picture is due and how long to wait for it. The pace counts from when the last
/// one was due, not from when it was finished, so work on a picture doesn't slow the next down.
/// After a slow picture it starts counting again instead of catching up.
fn next_picture(last_due: Instant, now: Instant, pace: Duration) -> (Instant, Duration) {
    let due = (last_due + pace).clamp(now, now + pace);
    (due, due - now)
}

#[cfg(test)]
#[path = "../../tests/shell/pace.rs"]
mod tests;
