//! The beat: tap tempo (D157) and a scene's specials on it (D158, D160).

use crate::lineup::lineup::Phase;
use crate::{Engine, tr, trf};

/// The beat: tap tempo and the effects' clock.
#[derive(Default)]
pub struct Tempo {
    /// When the last beat was: the last tap.
    pub(crate) beat_at: f64,
    /// Tap tempo (D157): the last taps, and the tempo they give (0: none yet).
    pub(crate) taps: Taps,
    pub tap_bpm: f64,
    /// The effects' clock (D169): seconds that run faster or slower with the tapped tempo, so
    /// every effect keeps its own speed against the beat and never jumps when the tempo changes.
    pub(crate) effects_clock: f64,
}

/// When the last taps came.
#[derive(Default)]
pub(crate) struct Taps(Vec<f64>);

impl Taps {
    /// One more tap at `now`; gives the tempo, the average of the last eight, from the
    /// second tap on.
    pub(crate) fn tap(&mut self, now: f64) -> Option<f64> {
        if self.0.last().is_some_and(|last| now - last > TAP_GAP) {
            self.0.clear();
        }
        self.0.push(now);
        if self.0.len() > TAPS {
            self.0.remove(0);
        }
        let intervals = self.0.len() - 1;
        let since_first = now - self.0[0];
        (intervals > 0 && since_first > 0.0).then(|| {
            (60.0 * intervals as f64 / since_first)
                .clamp(*BPM_RANGE.start(), *BPM_RANGE.end())
                .round()
        })
    }
}

/// Taps further apart than this start a new count.
const TAP_GAP: f64 = 2.0;
/// The tempo comes from this many taps at most.
const TAPS: usize = 8;
/// An effect's speed is set for this tempo: tapping 240 BPM plays every effect twice as fast.
use lc_model::{BPM_RANGE, EFFECT_BPM};

impl Engine {
    /// Tap on the beat (D157, D169): after two taps the tempo is the average of the last
    /// eight; every running effect (programmer, line-up, wing) without a beat of its own then
    /// follows it, keeping its own speed against the beat, and its waves start on the tap.
    pub fn tap_beat(&mut self) {
        let now = self.now;
        self.tempo.beat_at = now;
        let Some(bpm) = self.tempo.taps.tap(now) else {
            return self.say(tr("Tap again on the beat"));
        };
        self.tempo.tap_bpm = bpm;
        // On the beat: the effects' clock goes to the nearest beat (half a second of it).
        let beat = 60.0 / EFFECT_BPM;
        self.tempo.effects_clock = (self.tempo.effects_clock / beat).round() * beat;
        self.say(&trf("Tempo {} BPM", &[&bpm]));
    }

    /// The tempo now: tapped, else the song's, else 120.
    #[must_use]
    pub fn bpm(&self) -> f64 {
        if self.tempo.tap_bpm > 0.0 {
            return self.tempo.tap_bpm;
        }
        self.lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song))
            .and_then(|play| self.artist(play.artist)?.songs.get(play.song))
            .map(|song| song.bpm)
            .filter(|bpm| *bpm > 0.0)
            .unwrap_or(120.0)
    }

    /// How fast the effects' clock runs: the tapped tempo against [`EFFECT_BPM`], else 1.
    pub(crate) fn effect_speed(&self) -> f64 {
        if self.tempo.tap_bpm > 0.0 {
            self.tempo.tap_bpm / EFFECT_BPM
        } else {
            1.0
        }
    }

    /// Where in the beat it is, 0 to 1, counted from the last tap: for the beat light.
    #[must_use]
    pub fn beat_phase(&self) -> f64 {
        ((self.now - self.tempo.beat_at) * self.bpm() / 60.0).rem_euclid(1.0)
    }
}
